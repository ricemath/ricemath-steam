//! The C bulk call with statistics: `rm_steam_call_batch_stats` and the merge of two structures.
//!
//! The statistics are made by `ricemath_steam::bulk::call_batch_stats` (running mean and variance
//! by the update of Welford (1962); the merge of two parts by Chan, Golub and `LeVeque` (1983); the
//! text of both works was not read for this row, so no page or equation is cited). A call fills the
//! structure with the statistics of its own rows; `rm_steam_stats_merge` joins two structures.

use core::mem::size_of;

use ricemath_steam::bulk::{
    BulkStatistics, FUNCTIONS, Groups, Histogram, LimitCount, RunningSummary, call_batch_stats,
};

use crate::{
    RM_STEAM_BULK_LENGTH_MISMATCH, RM_STEAM_BULK_NULL_POINTER, RM_STEAM_BULK_OK,
    RM_STEAM_BULK_UNKNOWN_FUNCTION,
};

/// Result of the statistics functions: the `size` field is smaller than the structure the library
/// knows, or the two structures to merge differ in shape (limits, bins, groups).
pub const RM_STEAM_BULK_BAD_STATS: i32 = -5;

const MAX_IN: usize = 3;
const MAX_OUT: usize = 10;
/// The most limits in one structure.
pub const RM_STEAM_STATS_MAX_LIMITS: usize = 16;
/// The most groups in one structure.
pub const RM_STEAM_STATS_MAX_GROUPS: usize = 64;
const STATE_WORDS: usize = 12;

const _: () = assert!(size_of::<RunningSummary>() <= STATE_WORDS * 8);
const _: () = assert!(align_of::<RunningSummary>() <= 8);

/// The summary of one column: the fields are for reading; `state` is private to the library.
/// `size` is the size of this structure (the library sets it).
#[repr(C)]
#[derive(Debug, Clone, Copy)]
pub struct RmSteamSummary {
    /// The size in bytes of this structure; the first field, so the structure can grow.
    pub size: usize,
    /// The rows with a good value.
    pub count: u64,
    /// The rows that failed or gave a value that is not finite.
    pub failed: u64,
    /// NaN when `count` is 0.
    pub mean: f64,
    /// NaN when `count` is less than 2.
    pub variance: f64,
    /// NaN when `count` is less than 2.
    pub std_dev: f64,
    /// 1 when `min` and `min_row` are set, else 0.
    pub has_min: i32,
    /// 1 when `max` and `max_row` are set, else 0.
    pub has_max: i32,
    /// The row of the smallest value.
    pub min_row: u64,
    /// The smallest value.
    pub min: f64,
    /// The row of the largest value.
    pub max_row: u64,
    /// The largest value.
    pub max: f64,
    /// Private state of the library; copy it only whole.
    pub state: [u64; STATE_WORDS],
}

/// The statistics of one result column. `size` is the first field and holds `sizeof` of the
/// structure the caller knows, so that it can grow later.
#[repr(C)]
#[derive(Debug, Clone, Copy)]
pub struct RmSteamBulkStats {
    /// The size in bytes of this structure; the first field, so the structure can grow.
    pub size: usize,
    /// The index of the result column to summarize.
    pub column: usize,
    /// The row number of the first row of this call (the group numbers are indexed by it).
    pub first_row: u64,
    /// Filled by the call.
    pub summary: RmSteamSummary,
    /// The number of limits (at most `RM_STEAM_STATS_MAX_LIMITS`); 0 for none.
    pub n_limits: usize,
    /// The limits, `n_limits` values.
    pub limits: *const f64,
    /// Filled by the call: `n_limits` counts each.
    pub below: *mut u64,
    /// Rows with a value at or above each limit.
    pub at_or_above: *mut u64,
    /// The number of histogram bins; 0 for no histogram.
    pub bins: usize,
    /// The lower edge of the histogram.
    pub low: f64,
    /// The upper edge of the histogram.
    pub high: f64,
    /// Filled by the call: `bins` counts.
    pub bin_counts: *mut u64,
    /// Rows below `low`.
    pub hist_below: u64,
    /// Rows at `high` or above.
    pub hist_above: u64,
    /// The number of groups (at most `RM_STEAM_STATS_MAX_GROUPS`); 0 for none.
    pub n_groups: usize,
    /// The group number of each row of the file, indexed by row number.
    pub group_ids: *const u32,
    /// The length of `group_ids`.
    pub n_group_ids: usize,
    /// Filled by the call: `n_groups` summaries.
    pub groups: *mut RmSteamSummary,
}

fn nan_none(v: Option<f64>) -> f64 {
    v.unwrap_or(f64::NAN)
}

fn to_c(s: &RunningSummary) -> RmSteamSummary {
    let mut state = [0_u64; STATE_WORDS];
    // SAFETY: `state` is 8-aligned, at least `size_of::<RunningSummary>()` bytes, and does not
    // overlap `s`. The bytes copied are those of a valid value.
    unsafe {
        core::ptr::copy_nonoverlapping(
            core::ptr::from_ref(s).cast::<u8>(),
            state.as_mut_ptr().cast::<u8>(),
            size_of::<RunningSummary>(),
        );
    }
    let (min_row, min) = s.min().unwrap_or((0, f64::NAN));
    let (max_row, max) = s.max().unwrap_or((0, f64::NAN));
    RmSteamSummary {
        size: size_of::<RmSteamSummary>(),
        count: s.count(),
        failed: s.failed(),
        mean: nan_none(s.mean()),
        variance: nan_none(s.variance()),
        std_dev: nan_none(s.std_dev()),
        has_min: i32::from(s.min().is_some()),
        has_max: i32::from(s.max().is_some()),
        min_row,
        min,
        max_row,
        max,
        state,
    }
}

/// # Safety
/// `c.state` was written by `to_c` of this build.
unsafe fn from_c(c: &RmSteamSummary) -> RunningSummary {
    // SAFETY: by the contract the bytes of `state` are those of a valid `RunningSummary`, and
    // `state` is 8-aligned.
    unsafe { core::ptr::read(c.state.as_ptr().cast::<RunningSummary>()) }
}

/// Calls the function on `rows` rows as `rm_steam_call_batch` does, and fills `stats` (when it is
/// not NULL) with the statistics of the column `stats.column`.
///
/// `outputs` may be NULL, and a single `outputs[k]` may be NULL: that result is not stored and
/// nothing is written for it (only the statistics are wanted). With `stats` NULL the call is the
/// call of `rm_steam_call_batch`, with the same bits.
/// A bad row is counted as failed and left out of the statistics. The statistics describe the
/// results of the formula, not the uncertainty of the inputs.
///
/// Returns 0, `RM_STEAM_BULK_UNKNOWN_FUNCTION`, `RM_STEAM_BULK_NULL_POINTER`,
/// `RM_STEAM_BULK_LENGTH_MISMATCH` (also for a column, group number or limit count out of range)
/// or `RM_STEAM_BULK_BAD_STATS` (`stats.size` is too small).
///
/// # Safety
/// As `rm_steam_call_batch`; `stats` is NULL or points to a structure whose pointers are valid for
/// the counts it names, and whose `size` is its size.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rm_steam_call_batch_stats(
    function: i32,
    rows: usize,
    inputs: *const *const f64,
    input_lens: *const usize,
    outputs: *const *mut f64,
    row_status: *mut i32,
    stats: *mut RmSteamBulkStats,
) -> i32 {
    let Some(f) = u16::try_from(function)
        .ok()
        .and_then(|id| FUNCTIONS.get(usize::from(id)))
    else {
        return RM_STEAM_BULK_UNKNOWN_FUNCTION;
    };
    let (n_in, n_out) = (f.inputs.len().min(MAX_IN), f.outputs.len().min(MAX_OUT));
    if inputs.is_null() || input_lens.is_null() || (rows > 0 && row_status.is_null()) {
        return RM_STEAM_BULK_NULL_POINTER;
    }
    let mut ins: [&[f64]; MAX_IN] = [&[]; MAX_IN];
    for (k, slot) in ins.iter_mut().enumerate().take(n_in) {
        // SAFETY: the arrays have one entry for each input by the contract.
        let (len, data) = unsafe { (*input_lens.add(k), *inputs.add(k)) };
        *slot = if len == 0 {
            &[]
        } else if data.is_null() {
            return RM_STEAM_BULK_NULL_POINTER;
        } else {
            // SAFETY: `data` is not null and holds `len` doubles by the contract.
            unsafe { core::slice::from_raw_parts(data, len) }
        };
    }
    let mut outs: [Option<&mut [f64]>; MAX_OUT] = core::array::from_fn(|_| None);
    if !outputs.is_null() && rows > 0 {
        for (k, slot) in outs.iter_mut().enumerate().take(n_out) {
            // SAFETY: `outputs` has one pointer for each result by the contract.
            let data = unsafe { *outputs.add(k) };
            if !data.is_null() {
                // SAFETY: `data` is not null and holds `rows` doubles by the contract.
                *slot = Some(unsafe { core::slice::from_raw_parts_mut(data, rows) });
            }
        }
    }
    let status: &mut [i32] = if rows == 0 {
        &mut []
    } else {
        // SAFETY: `row_status` is not null and holds `rows` codes by the contract.
        unsafe { core::slice::from_raw_parts_mut(row_status, rows) }
    };
    let (Some(ins), Some(outs)) = (ins.get(..n_in), outs.get_mut(..n_out)) else {
        return RM_STEAM_BULK_NULL_POINTER;
    };
    // SAFETY: `stats` is NULL or valid by the contract.
    let Some(st) = (unsafe { stats.as_mut() }) else {
        let mut none: [BulkStatistics<'_, '_>; 0] = [];
        return code(call_batch_stats(f.id, ins, outs, status, 0, &mut none));
    };
    // SAFETY: `st` is valid; the pointers inside are valid by the contract.
    unsafe { with_stats(f.id, n_out, ins, outs, status, st) }
}

fn code(r: Result<(), ricemath_steam::bulk::CallError>) -> i32 {
    use ricemath_steam::bulk::CallError;
    match r {
        Ok(()) => RM_STEAM_BULK_OK,
        Err(CallError::UnknownFunction(_)) => RM_STEAM_BULK_UNKNOWN_FUNCTION,
        Err(_) => RM_STEAM_BULK_LENGTH_MISMATCH,
    }
}

/// # Safety
/// The pointers in `st` are valid for the counts they name.
unsafe fn with_stats(
    id: u16,
    n_out: usize,
    ins: &[&[f64]],
    outs: &mut [Option<&mut [f64]>],
    status: &mut [i32],
    st: &mut RmSteamBulkStats,
) -> i32 {
    if st.size < size_of::<RmSteamBulkStats>() {
        return RM_STEAM_BULK_BAD_STATS;
    }
    if st.column >= n_out
        || st.n_limits > RM_STEAM_STATS_MAX_LIMITS
        || st.n_groups > RM_STEAM_STATS_MAX_GROUPS
    {
        return RM_STEAM_BULK_LENGTH_MISMATCH;
    }
    if (st.n_limits > 0 && (st.limits.is_null() || st.below.is_null() || st.at_or_above.is_null()))
        || (st.bins > 0 && st.bin_counts.is_null())
        || (st.n_groups > 0 && (st.groups.is_null() || st.group_ids.is_null()))
    {
        return RM_STEAM_BULK_NULL_POINTER;
    }
    let mut summary = RunningSummary::new();
    let mut counts: [LimitCount; RM_STEAM_STATS_MAX_LIMITS] =
        core::array::from_fn(|_| LimitCount::new(0.0));
    for (k, c) in counts.iter_mut().enumerate().take(st.n_limits) {
        // SAFETY: `limits` holds `n_limits` values.
        *c = LimitCount::new(unsafe { *st.limits.add(k) });
    }
    let mut group_summaries = [RunningSummary::new(); RM_STEAM_STATS_MAX_GROUPS];
    let mut hist = if st.bins > 0 {
        // SAFETY: `bin_counts` holds `bins` counts.
        let slice = unsafe { core::slice::from_raw_parts_mut(st.bin_counts, st.bins) };
        match Histogram::new(st.low, st.high, slice) {
            Ok(h) => Some(h),
            Err(_) => return RM_STEAM_BULK_LENGTH_MISMATCH,
        }
    } else {
        None
    };
    let groups = if st.n_groups > 0 {
        // SAFETY: `group_ids` holds `n_group_ids` numbers.
        let ids = unsafe { core::slice::from_raw_parts(st.group_ids, st.n_group_ids) };
        group_summaries
            .get_mut(..st.n_groups)
            .map(|summaries| Groups { ids, summaries })
    } else {
        None
    };
    let Some(limits) = counts.get_mut(..st.n_limits) else {
        return RM_STEAM_BULK_LENGTH_MISMATCH;
    };
    let mut stats: [BulkStatistics<'_, '_>; MAX_OUT] =
        core::array::from_fn(|_| BulkStatistics::default());
    let mut mine = BulkStatistics {
        summary: Some(&mut summary),
        limits,
        histogram: hist.as_mut(),
        groups,
    };
    core::mem::swap(&mut mine, &mut stats[st.column]);
    let result = call_batch_stats(id, ins, outs, status, st.first_row, &mut stats[..n_out]);
    drop(stats);
    let r = code(result);
    if r != RM_STEAM_BULK_OK {
        return r;
    }
    st.summary = to_c(&summary);
    for (k, c) in counts.iter().enumerate().take(st.n_limits) {
        // SAFETY: `below` and `at_or_above` hold `n_limits` counts.
        unsafe {
            *st.below.add(k) = c.below;
            *st.at_or_above.add(k) = c.at_or_above;
        }
    }
    if let Some(h) = &hist {
        st.hist_below = h.below();
        st.hist_above = h.above();
    }
    for (k, g) in group_summaries.iter().enumerate().take(st.n_groups) {
        // SAFETY: `groups` holds `n_groups` summaries.
        unsafe { *st.groups.add(k) = to_c(g) };
    }
    RM_STEAM_BULK_OK
}

/// Adds the summary `other` to `target` (the join of two chunks). The count, the failed count, the
/// smallest and the largest with their rows equal one call over all rows; the last bits of the
/// mean and the standard deviation can differ.
///
/// Returns 0, `RM_STEAM_BULK_NULL_POINTER` or `RM_STEAM_BULK_BAD_STATS` (a `size` is too small).
///
/// # Safety
/// Both pointers are NULL or point to summaries made by this library.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rm_steam_summary_merge(
    target: *mut RmSteamSummary,
    other: *const RmSteamSummary,
) -> i32 {
    // SAFETY: valid or NULL by the contract.
    let (Some(a), Some(b)) = (unsafe { target.as_mut() }, unsafe { other.as_ref() }) else {
        return RM_STEAM_BULK_NULL_POINTER;
    };
    if a.size < size_of::<RmSteamSummary>() || b.size < size_of::<RmSteamSummary>() {
        return RM_STEAM_BULK_BAD_STATS;
    }
    // SAFETY: both were made by `to_c`.
    let (mut x, y) = unsafe { (from_c(a), from_c(b)) };
    x.merge(&y);
    *a = to_c(&x);
    RM_STEAM_BULK_OK
}

/// Adds the statistics `other` to `target`: the join of two chunks or of the parts of four threads.
/// Both need the same shape: the same limits in the same order, the same histogram edges and bins,
/// and the same number of groups. The summary, the limit counts, the bin counts and the group
/// summaries are added. `target` is not changed when the shapes differ.
///
/// Returns 0, `RM_STEAM_BULK_NULL_POINTER` or `RM_STEAM_BULK_BAD_STATS` (a size is too small or the
/// shapes differ).
///
/// # Safety
/// Both pointers are NULL or point to structures filled by `rm_steam_call_batch_stats`.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rm_steam_stats_merge(
    target: *mut RmSteamBulkStats,
    other: *const RmSteamBulkStats,
) -> i32 {
    // SAFETY: valid or NULL by the contract.
    let (Some(a), Some(b)) = (unsafe { target.as_mut() }, unsafe { other.as_ref() }) else {
        return RM_STEAM_BULK_NULL_POINTER;
    };
    if a.size < size_of::<RmSteamBulkStats>() || b.size < size_of::<RmSteamBulkStats>() {
        return RM_STEAM_BULK_BAD_STATS;
    }
    let same = a.n_limits == b.n_limits
        && a.bins == b.bins
        && a.n_groups == b.n_groups
        && a.low.to_bits() == b.low.to_bits()
        && a.high.to_bits() == b.high.to_bits()
        && a.n_limits <= RM_STEAM_STATS_MAX_LIMITS
        && a.n_groups <= RM_STEAM_STATS_MAX_GROUPS;
    if !same {
        return RM_STEAM_BULK_BAD_STATS;
    }
    if (a.n_limits > 0
        && (a.limits.is_null()
            || b.limits.is_null()
            || a.below.is_null()
            || b.below.is_null()
            || a.at_or_above.is_null()
            || b.at_or_above.is_null()))
        || (a.bins > 0 && (a.bin_counts.is_null() || b.bin_counts.is_null()))
        || (a.n_groups > 0 && (a.groups.is_null() || b.groups.is_null()))
    {
        return RM_STEAM_BULK_NULL_POINTER;
    }
    for k in 0..a.n_limits {
        // SAFETY: both limit arrays hold `n_limits` values.
        let same_limit = unsafe { (*a.limits.add(k)).to_bits() == (*b.limits.add(k)).to_bits() };
        if !same_limit {
            return RM_STEAM_BULK_BAD_STATS;
        }
    }
    // SAFETY: both were made by `to_c`.
    let (mut x, y) = unsafe { (from_c(&a.summary), from_c(&b.summary)) };
    x.merge(&y);
    a.summary = to_c(&x);
    for k in 0..a.n_limits {
        // SAFETY: the count arrays hold `n_limits` values.
        unsafe {
            *a.below.add(k) = (*a.below.add(k)).saturating_add(*b.below.add(k));
            *a.at_or_above.add(k) = (*a.at_or_above.add(k)).saturating_add(*b.at_or_above.add(k));
        }
    }
    for k in 0..a.bins {
        // SAFETY: the bin arrays hold `bins` counts.
        unsafe {
            *a.bin_counts.add(k) = (*a.bin_counts.add(k)).saturating_add(*b.bin_counts.add(k))
        };
    }
    a.hist_below = a.hist_below.saturating_add(b.hist_below);
    a.hist_above = a.hist_above.saturating_add(b.hist_above);
    for k in 0..a.n_groups {
        // SAFETY: the group arrays hold `n_groups` summaries made by `to_c`.
        unsafe {
            let (ga, gb) = (&mut *a.groups.add(k), &*b.groups.add(k));
            let (mut x, y) = (from_c(ga), from_c(gb));
            x.merge(&y);
            *ga = to_c(&x);
        }
    }
    RM_STEAM_BULK_OK
}
