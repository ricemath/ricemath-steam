//! Statistics of the bulk call of the WebAssembly module.
//!
//! The library makes the statistics inside the one bulk call (`rm_steam_call_batch_stats`) and
//! joins two results with `rm_steam_stats_merge`. This file only moves the numbers between the
//! module memory and the host: it holds no mean, deviation or sum loop. The result is a list of
//! 8-byte words (`stats_words_ptr`, `stats_words_len`); the layout is in `docs/guide/bulk-data.md`.
//!
//! Words: 9 header words (column, first row, number of limits, bins, low, high, rows below the
//! histogram, rows above it, number of groups), the summary (23 words), the limits, the counts
//! below each limit, the counts at or above, the bin counts, then one summary for each group. The
//! words of a summary: count, failed, mean, variance, standard deviation, has smallest, has
//! largest, smallest row, smallest, largest row, largest, then 12 words of private state that only
//! the merge reads.

use core::cell::RefCell;
use core::mem::size_of;

use ricemath_steam_capi::{
    RM_STEAM_STATS_MAX_GROUPS, RM_STEAM_STATS_MAX_LIMITS, RmSteamBulkStats, RmSteamSummary,
    rm_steam_stats_merge,
};

use super::{MAX_VALUES, address, bulk_run};

const SUMMARY_WORDS: usize = 23;
const NONE: usize = 0;

/// The structure of one statistics result and the arrays it points to.
struct Owned {
    column: usize,
    first_row: u64,
    limits: Vec<f64>,
    bins: usize,
    low: f64,
    high: f64,
    ids: Vec<u32>,
    n_groups: usize,
    summary: RmSteamSummary,
    below: Vec<u64>,
    above: Vec<u64>,
    counts: Vec<u64>,
    hist_below: u64,
    hist_above: u64,
    groups: Vec<RmSteamSummary>,
}

fn blank() -> RmSteamSummary {
    RmSteamSummary {
        size: size_of::<RmSteamSummary>(),
        count: 0,
        failed: 0,
        mean: f64::NAN,
        variance: f64::NAN,
        std_dev: f64::NAN,
        has_min: 0,
        has_max: 0,
        min_row: 0,
        min: f64::NAN,
        max_row: 0,
        max: f64::NAN,
        state: [0; 12],
    }
}

impl Owned {
    fn new(column: usize, first_row: u64, limits: Vec<f64>, ids: Vec<u32>) -> Self {
        let n = limits.len();
        Self {
            column,
            first_row,
            limits,
            bins: 0,
            low: 0.0,
            high: 0.0,
            ids,
            n_groups: 0,
            summary: blank(),
            below: vec![0; n],
            above: vec![0; n],
            counts: Vec::new(),
            hist_below: 0,
            hist_above: 0,
            groups: Vec::new(),
        }
    }

    fn with_shape(mut self, bins: usize, low: f64, high: f64, n_groups: usize) -> Self {
        self.bins = bins;
        self.low = low;
        self.high = high;
        self.n_groups = n_groups;
        self.counts = vec![0; bins];
        self.groups = vec![blank(); n_groups];
        self
    }

    /// The C structure; its pointers point into `self`.
    fn as_c(&mut self) -> RmSteamBulkStats {
        RmSteamBulkStats {
            size: size_of::<RmSteamBulkStats>(),
            column: self.column,
            first_row: self.first_row,
            summary: self.summary,
            n_limits: self.limits.len(),
            limits: self.limits.as_ptr(),
            below: self.below.as_mut_ptr(),
            at_or_above: self.above.as_mut_ptr(),
            bins: self.bins,
            low: self.low,
            high: self.high,
            bin_counts: self.counts.as_mut_ptr(),
            hist_below: self.hist_below,
            hist_above: self.hist_above,
            n_groups: self.n_groups,
            group_ids: self.ids.as_ptr(),
            n_group_ids: self.ids.len(),
            groups: self.groups.as_mut_ptr(),
        }
    }

    fn take(&mut self, c: &RmSteamBulkStats) {
        self.summary = c.summary;
        self.hist_below = c.hist_below;
        self.hist_above = c.hist_above;
    }

    fn words(&self) -> Vec<u64> {
        let mut w = vec![
            self.column as u64,
            self.first_row,
            self.limits.len() as u64,
            self.bins as u64,
            self.low.to_bits(),
            self.high.to_bits(),
            self.hist_below,
            self.hist_above,
            self.n_groups as u64,
        ];
        put_summary(&mut w, &self.summary);
        w.extend(self.limits.iter().map(|x| x.to_bits()));
        w.extend(&self.below);
        w.extend(&self.above);
        w.extend(&self.counts);
        for g in &self.groups {
            put_summary(&mut w, g);
        }
        w
    }

    /// Reads the words of `w`; `None` when the length does not fit the header.
    fn from_words(w: &[u64]) -> Option<Self> {
        let mut r = Reader(w);
        let column = usize::try_from(r.one()?).ok()?;
        let first_row = r.one()?;
        let n = usize::try_from(r.one()?).ok()?;
        let bins = usize::try_from(r.one()?).ok()?;
        let low = f64::from_bits(r.one()?);
        let high = f64::from_bits(r.one()?);
        let hist_below = r.one()?;
        let hist_above = r.one()?;
        let n_groups = usize::try_from(r.one()?).ok()?;
        if n > RM_STEAM_STATS_MAX_LIMITS
            || n_groups > RM_STEAM_STATS_MAX_GROUPS
            || bins > MAX_VALUES
        {
            return None;
        }
        let summary = get_summary(r.many(SUMMARY_WORDS)?)?;
        let limits = r.many(n)?.iter().map(|b| f64::from_bits(*b)).collect();
        let below = r.many(n)?.to_vec();
        let above = r.many(n)?.to_vec();
        let counts = r.many(bins)?.to_vec();
        let mut groups = Vec::new();
        for _ in 0..n_groups {
            groups.push(get_summary(r.many(SUMMARY_WORDS)?)?);
        }
        if !r.0.is_empty() {
            return None;
        }
        Some(Self {
            column,
            first_row,
            limits,
            bins,
            low,
            high,
            ids: Vec::new(),
            n_groups,
            summary,
            below,
            above,
            counts,
            hist_below,
            hist_above,
            groups,
        })
    }
}

/// A cursor over the words of a result.
struct Reader<'a>(&'a [u64]);

impl<'a> Reader<'a> {
    fn many(&mut self, k: usize) -> Option<&'a [u64]> {
        let (head, rest) = self.0.split_at_checked(k)?;
        self.0 = rest;
        Some(head)
    }

    fn one(&mut self) -> Option<u64> {
        self.many(1)?.first().copied()
    }
}

fn put_summary(w: &mut Vec<u64>, s: &RmSteamSummary) {
    w.extend([
        s.count,
        s.failed,
        s.mean.to_bits(),
        s.variance.to_bits(),
        s.std_dev.to_bits(),
        u64::from(s.has_min.unsigned_abs()),
        u64::from(s.has_max.unsigned_abs()),
        s.min_row,
        s.min.to_bits(),
        s.max_row,
        s.max.to_bits(),
    ]);
    w.extend(s.state);
}

fn get_summary(w: &[u64]) -> Option<RmSteamSummary> {
    let mut r = Reader(w);
    let count = r.one()?;
    let failed = r.one()?;
    let mean = f64::from_bits(r.one()?);
    let variance = f64::from_bits(r.one()?);
    let std_dev = f64::from_bits(r.one()?);
    let has_min = i32::from(r.one()? != 0);
    let has_max = i32::from(r.one()? != 0);
    let min_row = r.one()?;
    let min = f64::from_bits(r.one()?);
    let max_row = r.one()?;
    let max = f64::from_bits(r.one()?);
    let mut state = [0_u64; 12];
    state.copy_from_slice(r.many(12)?);
    Some(RmSteamSummary {
        size: size_of::<RmSteamSummary>(),
        count,
        failed,
        mean,
        variance,
        std_dev,
        has_min,
        has_max,
        min_row,
        min,
        max_row,
        max,
        state,
    })
}

struct Work {
    config: Option<Owned>,
    values: bool,
    aux: Vec<f64>,
    ids: Vec<u32>,
    words: Vec<u64>,
    slots: [Vec<u64>; 2],
}

thread_local! {
    static WORK: RefCell<Work> = const {
        RefCell::new(Work { config: None, values: true, aux: Vec::new(), ids: Vec::new(), words: Vec::new(), slots: [Vec::new(), Vec::new()] })
    };
}

fn with_work<R>(f: impl FnOnce(&mut Work) -> R) -> R {
    WORK.with(|w| f(&mut w.borrow_mut()))
}

/// Sets the statistics wanted by the next `rm_steam_wasm_bulk_call_stats`: the result column
/// (0 is the first), the first row number, the number of limits, the histogram bins (0 for none),
/// the length of the group list and `values` (0 to store no result column). The number of groups
/// is the largest group number plus 1. Returns the address of a list of `2 + n_limits` numbers
/// (the histogram low and high edges, then the limits) that the host fills; the group numbers go
/// to the address of `rm_steam_wasm_stats_ids_ptr`. Returns 0 for a size that is too large.
#[unsafe(no_mangle)]
pub extern "C" fn rm_steam_wasm_stats_prepare(
    column: u32,
    first_row: u32,
    n_limits: u32,
    bins: u32,
    n_ids: u32,
    values: u32,
) -> u32 {
    let (n_limits, bins, n_ids) = (
        usize::try_from(n_limits).unwrap_or(usize::MAX),
        usize::try_from(bins).unwrap_or(usize::MAX),
        usize::try_from(n_ids).unwrap_or(usize::MAX),
    );
    if n_limits > RM_STEAM_STATS_MAX_LIMITS || bins > MAX_VALUES || n_ids > MAX_VALUES {
        return 0;
    }
    with_work(|w| {
        w.aux.clear();
        w.aux.resize(n_limits + 2, 0.0);
        w.ids.clear();
        w.ids.resize(n_ids, 0);
        let cfg = Owned::new(
            usize::try_from(column).unwrap_or(NONE),
            u64::from(first_row),
            vec![0.0; n_limits],
            Vec::new(),
        )
        .with_shape(bins, 0.0, 0.0, 0);
        w.config = Some(cfg);
        w.values = values != 0;
        address(w.aux.as_ptr())
    })
}

/// The bulk call with the statistics asked for by `rm_steam_wasm_stats_prepare`; the library
/// makes them in this one call. Returns the code of the library (0, -1, -2, -3, or -5 for a
/// shape that it refuses). The words are then at `rm_steam_wasm_stats_words_ptr`.
#[unsafe(no_mangle)]
pub extern "C" fn rm_steam_wasm_bulk_call_stats(id: u32) -> i32 {
    let Some((mut cfg, values)) = with_work(|w| {
        let mut cfg = w.config.take()?;
        cfg.low = w.aux.first().copied().unwrap_or(0.0);
        cfg.high = w.aux.get(1).copied().unwrap_or(0.0);
        for (dst, src) in cfg.limits.iter_mut().zip(w.aux.iter().skip(2)) {
            *dst = *src;
        }
        cfg.ids.clone_from(&w.ids);
        let groups = cfg.ids.iter().max().map_or(0, |m| {
            usize::try_from(*m).unwrap_or(usize::MAX).saturating_add(1)
        });
        cfg.n_groups = groups.min(RM_STEAM_STATS_MAX_GROUPS + 1);
        cfg.groups = vec![blank(); cfg.n_groups];
        Some((cfg, w.values))
    }) else {
        return -2;
    };
    let mut c = cfg.as_c();
    let rc = bulk_run(id, &raw mut c, values);
    if rc == 0 {
        cfg.take(&c);
        let words = cfg.words();
        with_work(|w| w.words = words);
    }
    with_work(|w| w.config = Some(cfg));
    rc
}

/// The address of the list of group numbers (4 bytes each) set by `rm_steam_wasm_stats_prepare`.
#[unsafe(no_mangle)]
pub extern "C" fn rm_steam_wasm_stats_ids_ptr() -> u32 {
    with_work(|w| address(w.ids.as_ptr()))
}

/// The address of the words of the last statistics result.
#[unsafe(no_mangle)]
pub extern "C" fn rm_steam_wasm_stats_words_ptr() -> u32 {
    with_work(|w| address(w.words.as_ptr()))
}

/// The number of words of the last statistics result.
#[unsafe(no_mangle)]
pub extern "C" fn rm_steam_wasm_stats_words_len() -> u32 {
    with_work(|w| u32::try_from(w.words.len()).unwrap_or(0))
}

/// Makes room for `n` words in slot 0 or 1 (the two results to merge) and returns their address;
/// 0 for a bad slot or size.
#[unsafe(no_mangle)]
pub extern "C" fn rm_steam_wasm_stats_slot(slot: u32, n: u32) -> u32 {
    let n = usize::try_from(n).unwrap_or(usize::MAX);
    if n > MAX_VALUES {
        return 0;
    }
    with_work(|w| {
        let Some(v) = usize::try_from(slot).ok().and_then(|i| w.slots.get_mut(i)) else {
            return 0;
        };
        v.clear();
        v.resize(n.max(1), 0);
        v.truncate(n);
        v.reserve(1);
        address(v.as_ptr())
    })
}

/// Joins the results in slot 0 and slot 1 with `rm_steam_stats_merge` of the library. Returns 0,
/// -5 (the shapes differ or a slot is not a result) and leaves the joined words at the words
/// address.
#[unsafe(no_mangle)]
pub extern "C" fn rm_steam_wasm_stats_merge() -> i32 {
    let parsed = with_work(|w| {
        let [x, y] = &w.slots;
        (Owned::from_words(x), Owned::from_words(y))
    });
    let (Some(mut a), Some(mut b)) = parsed else {
        return -5;
    };
    let mut ca = a.as_c();
    let cb = b.as_c();
    // SAFETY: both structures are valid, are of the size of this build and point into `a` and
    // `b`, which live until the end of this function and hold the counts the headers name.
    let rc = unsafe { rm_steam_stats_merge(&raw mut ca, &raw const cb) };
    if rc == 0 {
        a.take(&ca);
        let words = a.words();
        with_work(|w| w.words = words);
    }
    rc
}
