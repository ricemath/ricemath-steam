//! The C statistics call: filled fields equal the Rust statistics, NULL means none, merge equals
//! one call over all rows (row STEAM-BULK-4-STATISTICS-IN-A-CALL-RS-C-PYTHON-2).

#[cfg(test)]
mod tests {

    use core::mem::size_of;
    use core::ptr::null_mut;
    use ricemath_steam::bulk::{
        BulkStatistics, Groups, Histogram, LimitCount, RunningSummary, call_batch,
        call_batch_stats, find,
    };
    use ricemath_steam_capi::{
        RM_STEAM_BULK_BAD_STATS, RM_STEAM_BULK_OK, RmSteamBulkStats, RmSteamSummary,
        rm_steam_call_batch, rm_steam_call_batch_stats, rm_steam_stats_merge,
        rm_steam_summary_merge,
    };

    fn temps() -> Vec<f64> {
        (0..60)
            .map(|i| {
                if i % 7 == 3 {
                    -1.0
                } else {
                    280.0 + f64::from(i) * 5.3
                }
            })
            .collect()
    }

    fn id() -> u16 {
        find("saturation_pressure").map_or(0, |f| f.id)
    }

    /// The stats structure over the buffers; `size` is the size of the structure.
    fn make(first_row: u64, b: &mut Bufs, ids: &[u32]) -> RmSteamBulkStats {
        RmSteamBulkStats {
            size: size_of::<RmSteamBulkStats>(),
            column: 0,
            first_row,
            summary: dummy(),
            n_limits: LIMITS.len(),
            limits: LIMITS.as_ptr(),
            below: b.below.as_mut_ptr(),
            at_or_above: b.above.as_mut_ptr(),
            bins: b.bins.len(),
            low: 0.0,
            high: 10_000.0,
            bin_counts: b.bins.as_mut_ptr(),
            hist_below: 0,
            hist_above: 0,
            n_groups: b.groups.len(),
            group_ids: ids.as_ptr(),
            n_group_ids: ids.len(),
            groups: b.groups.as_mut_ptr(),
        }
    }

    fn dummy() -> RmSteamSummary {
        // SAFETY: all fields are plain numbers; zero is a valid value of each.
        unsafe { core::mem::zeroed() }
    }

    fn c_stats(t: &[f64], from: usize, to: usize, st: &mut RmSteamBulkStats) -> Vec<i32> {
        let rows = to - from;
        let ins = [t[from..to].as_ptr()];
        let lens = [rows];
        let mut status = vec![-1_i32; rows];
        let outs: [*mut f64; 1] = [null_mut()];
        // SAFETY: one input and one result; the stats pointers hold the counts they name.
        let r = unsafe {
            rm_steam_call_batch_stats(
                i32::from(id()),
                rows,
                ins.as_ptr(),
                lens.as_ptr(),
                outs.as_ptr(),
                status.as_mut_ptr(),
                st,
            )
        };
        assert_eq!(r, RM_STEAM_BULK_OK);
        status
    }

    struct Bufs {
        below: Vec<u64>,
        above: Vec<u64>,
        bins: Vec<u64>,
        groups: Vec<RmSteamSummary>,
    }

    fn bufs() -> Bufs {
        Bufs {
            below: vec![0; 2],
            above: vec![0; 2],
            bins: vec![0; 5],
            groups: vec![dummy(); 3],
        }
    }

    const LIMITS: [f64; 2] = [0.01, 1.0];

    fn ids(n: usize) -> Vec<u32> {
        (0..n).map(|i| u32::try_from(i % 3).unwrap()).collect()
    }

    /// The Rust statistics of rows `from..to` (first row `from`), as the second pass.
    fn rust_stats(
        t: &[f64],
        from: usize,
        to: usize,
    ) -> (RunningSummary, Vec<LimitCount>, Vec<u64>) {
        let all = ids(t.len());
        let mut s = RunningSummary::new();
        let mut lc: Vec<LimitCount> = LIMITS.iter().map(|l| LimitCount::new(*l)).collect();
        let mut counts = vec![0_u64; 5];
        let mut h = Histogram::new(0.0, 10_000.0, &mut counts).unwrap();
        let mut gs = [RunningSummary::new(); 3];
        let mut status = vec![0; to - from];
        let mut parts = [BulkStatistics {
            summary: Some(&mut s),
            limits: &mut lc,
            histogram: Some(&mut h),
            groups: Some(Groups {
                ids: &all,
                summaries: &mut gs,
            }),
        }];
        call_batch_stats(
            id(),
            &[&t[from..to]],
            &mut [None],
            &mut status,
            from as u64,
            &mut parts,
        )
        .unwrap();
        (s, lc, counts)
    }

    fn same(a: &RmSteamSummary, b: &RunningSummary) {
        assert_eq!((a.count, a.failed), (b.count(), b.failed()));
        assert_eq!(a.mean.to_bits(), b.mean().unwrap().to_bits());
        assert_eq!(a.std_dev.to_bits(), b.std_dev().unwrap().to_bits());
        let (r, v) = b.min().unwrap();
        assert_eq!((a.min_row, a.min.to_bits()), (r, v.to_bits()));
        let (r, v) = b.max().unwrap();
        assert_eq!((a.max_row, a.max.to_bits()), (r, v.to_bits()));
    }

    #[test]
    fn filled_fields_equal_the_rust_statistics() {
        // Given a C call with a stats structure whose first field is its size, when it runs, then the fields equal the Rust statistics.
        let t = temps();
        let (g, mut b) = (ids(t.len()), bufs());
        let mut st = make(0, &mut b, &g);
        assert_eq!(st.size, size_of::<RmSteamBulkStats>());
        c_stats(&t, 0, t.len(), &mut st);
        let (s, lc, counts) = rust_stats(&t, 0, t.len());
        same(&st.summary, &s);
        assert!(st.summary.failed > 0);
        for (k, c) in lc.iter().enumerate() {
            assert_eq!((b.below[k], b.above[k]), (c.below, c.at_or_above));
        }
        assert_eq!(b.bins, counts);
        assert_eq!(b.groups.iter().map(|x| x.count + x.failed).sum::<u64>(), 60);
    }

    #[test]
    fn null_stats_has_the_bits_of_the_present_function() {
        // Given a NULL statistics pointer, when the call runs, then the result bits equal rm_steam_call_batch.
        let t = temps();
        let n = t.len();
        let ins = [t.as_ptr()];
        let lens = [n];
        let (mut a, mut b) = (vec![0.0; n], vec![0.0; n]);
        let (mut sa, mut sb) = (vec![0; n], vec![0; n]);
        let (pa, pb) = ([a.as_mut_ptr()], [b.as_mut_ptr()]);
        // SAFETY: one input and one result with `n` rows.
        let r1 = unsafe {
            
                rm_steam_call_batch(
                    i32::from(id()),
                    n,
                    ins.as_ptr(),
                    lens.as_ptr(),
                    pa.as_ptr(),
                    sa.as_mut_ptr()
                )
        };
        assert_eq!(r1, 0);
        // SAFETY: as above; a NULL stats pointer is allowed.
        let r2 = unsafe {
            rm_steam_call_batch_stats(
                    i32::from(id()),
                    n,
                    ins.as_ptr(),
                    lens.as_ptr(),
                    pb.as_ptr(),
                    sb.as_mut_ptr(),
                    null_mut()
                )
        };
        assert_eq!(r2, 0);
        assert_eq!(sa, sb);
        let bits = |v: &[f64]| v.iter().map(|x| x.to_bits()).collect::<Vec<_>>();
        assert_eq!(bits(&a), bits(&b));
        let mut check = vec![0.0; n];
        call_batch(id(), &[&t], &mut [&mut check], &mut vec![0; n]).unwrap();
        assert_eq!(bits(&a), bits(&check));
    }

    #[test]
    fn merge_of_two_structures_equals_one_call_and_a_small_size_is_refused() {
        // Given two C structures of two chunks, when the merge runs, then the result equals one call over all rows.
        let t = temps();
        let g = ids(t.len());
        let (mut b1, mut b2, mut all) = (bufs(), bufs(), bufs());
        let mut s1 = make(0, &mut b1, &g);
        let mut s2 = make(25, &mut b2, &g);
        let mut sa = make(0, &mut all, &g);
        c_stats(&t, 0, 25, &mut s1);
        c_stats(&t, 25, 60, &mut s2);
        c_stats(&t, 0, 60, &mut sa);
        // SAFETY: both structures were filled by the call.
        let merged = unsafe { rm_steam_stats_merge(&raw mut s1, &raw const s2) };
        assert_eq!(merged, 0);
        assert_eq!(
            (s1.summary.count, s1.summary.failed),
            (sa.summary.count, sa.summary.failed)
        );
        assert_eq!(
            (s1.summary.min.to_bits(), s1.summary.min_row),
            (sa.summary.min.to_bits(), sa.summary.min_row)
        );
        assert_eq!(
            (s1.summary.max.to_bits(), s1.summary.max_row),
            (sa.summary.max.to_bits(), sa.summary.max_row)
        );
        assert!((s1.summary.mean - sa.summary.mean).abs() <= 1e-9 * sa.summary.mean.abs());
        assert_eq!(
            (b1.below, b1.above, b1.bins),
            (all.below, all.above, all.bins)
        );
        for (x, y) in b1.groups.iter().zip(&all.groups) {
            assert_eq!((x.count, x.failed), (y.count, y.failed));
        }
        // the summary merge alone, and a size that is too small
        let (mut x, y) = (b2.groups[0], b2.groups[1]);
        // SAFETY: both summaries were made by the call.
        let merged_x = unsafe { rm_steam_summary_merge(&raw mut x, &raw const y) };
        assert_eq!(merged_x, 0);
        x.size = 8;
        // SAFETY: as above.
        let refused = unsafe { rm_steam_summary_merge(&raw mut x, &raw const y) };
        assert_eq!(refused, RM_STEAM_BULK_BAD_STATS);
        s2.size = 8;
        // SAFETY: as above.
        let refused_all = unsafe { rm_steam_stats_merge(&raw mut s1, &raw const s2) };
        assert_eq!(refused_all, RM_STEAM_BULK_BAD_STATS);
    }
}
