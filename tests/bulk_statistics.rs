//! Acceptance tests of `call_batch_stats` and `merge_statistics`
//! (row STEAM-BULK-4-STATISTICS-IN-A-CALL-RS-C-PYTHON-1).

use ricemath_steam::bulk::{
    BulkStatistics, CallError, Groups, Histogram, LimitCount, RunningSummary, call_batch,
    call_batch_stats, find, merge_statistics,
};

fn temps(n: u32) -> Vec<f64> {
    (0..n)
        .map(|i| {
            if i % 7 == 3 {
                -1.0
            } else {
                280.0 + f64::from(i) * 0.37
            }
        })
        .collect()
}

fn id() -> u16 {
    find("saturation_pressure").map_or(0, |f| f.id)
}

/// Second pass: the stored results with their status.
fn stored(t: &[f64]) -> (Vec<f64>, Vec<i32>) {
    let mut p = vec![0.0; t.len()];
    let mut st = vec![0; t.len()];
    call_batch(id(), &[t], &mut [&mut p], &mut st).unwrap();
    (p, st)
}

fn good(t: &[f64]) -> Vec<(u64, f64)> {
    let (p, st) = stored(t);
    p.iter()
        .zip(&st)
        .enumerate()
        .filter(|(_, (_, s))| **s == 0)
        .map(|(i, (v, _))| (i as u64, *v))
        .collect()
}

fn run(t: &[f64], first: u64, s: &mut RunningSummary) {
    let mut st = vec![0; t.len()];
    let mut stats = [BulkStatistics {
        summary: Some(s),
        ..Default::default()
    }];
    call_batch_stats(id(), &[t], &mut [None], &mut st, first, &mut stats).unwrap();
}

#[test]
fn summary_equals_second_pass_and_failed_rows_are_left_out() {
    let t = temps(100);
    let mut s = RunningSummary::new();
    run(&t, 0, &mut s);
    let g = good(&t);
    assert_eq!(s.count(), g.len() as u64);
    assert_eq!(s.failed(), (t.len() - g.len()) as u64);
    let mean = g.iter().map(|x| x.1).sum::<f64>() / f64::from(u32::try_from(g.len()).unwrap());
    assert!((s.mean().unwrap() - mean).abs() <= 1e-12 * mean.abs());
    let var = g.iter().map(|x| (x.1 - mean).powi(2)).sum::<f64>()
        / (f64::from(u32::try_from(g.len()).unwrap()) - 1.0);
    assert!((s.variance().unwrap() - var).abs() <= 1e-9 * var);
    let mn = g.iter().fold(g[0], |a, b| if b.1 < a.1 { *b } else { a });
    let mx = g.iter().fold(g[0], |a, b| if b.1 > a.1 { *b } else { a });
    assert_eq!(s.min(), Some(mn));
    assert_eq!(s.max(), Some(mx));
}

#[test]
fn no_statistics_gives_the_same_bits_as_call_batch() {
    let t = temps(50);
    let (p, st) = stored(&t);
    let mut p2 = vec![0.0; t.len()];
    let mut st2 = vec![0; t.len()];
    call_batch_stats(id(), &[&t], &mut [Some(&mut p2)], &mut st2, 0, &mut []).unwrap();
    assert_eq!(st, st2);
    for (a, b) in p.iter().zip(&p2) {
        assert_eq!(a.to_bits(), b.to_bits());
    }
}

#[test]
fn chunks_continue_on_one_summary() {
    let t = temps(90);
    let mut whole = RunningSummary::new();
    run(&t, 0, &mut whole);
    let mut s = RunningSummary::new();
    for (k, c) in t.chunks(25).enumerate() {
        run(c, (k * 25) as u64, &mut s);
    }
    assert_eq!(s.max(), whole.max());
    assert_eq!(s.min(), whole.min());
    assert_eq!(s.count(), whole.count());
}

#[test]
fn groups_have_the_summary_of_their_rows() {
    let t = temps(60);
    let ids: Vec<u32> = (0..60_u32).map(|i| i % 3).collect();
    let mut sums = [RunningSummary::new(); 3];
    let mut st = vec![0; 60];
    let mut stats = [BulkStatistics {
        groups: Some(Groups {
            ids: &ids,
            summaries: &mut sums,
        }),
        ..Default::default()
    }];
    call_batch_stats(id(), &[&t], &mut [None], &mut st, 0, &mut stats).unwrap();
    let g = good(&t);
    for (k, s) in sums.iter().enumerate() {
        let rows: Vec<_> = g.iter().filter(|(r, _)| r % 3 == k as u64).collect();
        assert_eq!(s.count(), rows.len() as u64);
        let mx = rows
            .iter()
            .fold(*rows[0], |a, b| if b.1 > a.1 { **b } else { a });
        assert_eq!(s.max(), Some(mx));
    }
}

#[test]
fn limits_and_histogram_equal_second_pass() {
    let t = temps(80);
    let g = good(&t);
    let (lo, hi) = (g[10].1, g[40].1);
    let mut limits = [LimitCount::new(lo), LimitCount::new(hi)];
    let mut bins = [0_u64; 8];
    let mut h = Histogram::new(lo, hi, &mut bins).unwrap();
    let mut st = vec![0; 80];
    let mut stats = [BulkStatistics {
        limits: &mut limits,
        histogram: Some(&mut h),
        ..Default::default()
    }];
    call_batch_stats(id(), &[&t], &mut [None], &mut st, 0, &mut stats).unwrap();
    assert_eq!(
        limits[0].below,
        g.iter().filter(|x| x.1 < lo).count() as u64
    );
    assert_eq!(
        limits[1].at_or_above,
        g.iter().filter(|x| x.1 >= hi).count() as u64
    );
    assert_eq!(h.below(), limits[0].below);
    assert_eq!(h.above(), g.iter().filter(|x| x.1 >= hi).count() as u64);
    assert_eq!(
        h.counts().iter().sum::<u64>() + h.below() + h.above(),
        g.len() as u64
    );
}

#[test]
fn absent_column_gives_the_same_statistics_as_a_stored_column() {
    let t = temps(40);
    let mut a = RunningSummary::new();
    run(&t, 0, &mut a);
    let mut b = RunningSummary::new();
    let mut p = vec![0.0; 40];
    let mut st = vec![0; 40];
    let mut stats = [BulkStatistics {
        summary: Some(&mut b),
        ..Default::default()
    }];
    call_batch_stats(id(), &[&t], &mut [Some(&mut p)], &mut st, 0, &mut stats).unwrap();
    assert_eq!(a, b);
    assert!(p[3].is_nan());
}

#[test]
fn four_threads_merge_equals_one_call() {
    let t = temps(100);
    let mut whole = RunningSummary::new();
    let mut hb = [0_u64; 5];
    let mut hw = Histogram::new(0.0, 1.0e6, &mut hb).unwrap();
    {
        let mut st = vec![0; 100];
        let mut stats = [BulkStatistics {
            summary: Some(&mut whole),
            histogram: Some(&mut hw),
            ..Default::default()
        }];
        call_batch_stats(id(), &[&t], &mut [None], &mut st, 0, &mut stats).unwrap();
    }
    let mut sums = [RunningSummary::new(); 4];
    let mut bins = [[0_u64; 5]; 4];
    let mut hists: Vec<Histogram<'_>> = bins
        .iter_mut()
        .map(|b| Histogram::new(0.0, 1.0e6, b).unwrap())
        .collect();
    for (k, ((c, s), h)) in t
        .chunks(25)
        .zip(sums.iter_mut())
        .zip(hists.iter_mut())
        .enumerate()
    {
        let mut st = vec![0; c.len()];
        let mut stats = [BulkStatistics {
            summary: Some(s),
            histogram: Some(h),
            ..Default::default()
        }];
        call_batch_stats(
            id(),
            &[c],
            &mut [None],
            &mut st,
            (k * 25) as u64,
            &mut stats,
        )
        .unwrap();
    }
    let mut total_s = RunningSummary::new();
    let mut tb = [0_u64; 5];
    let mut total_h = Histogram::new(0.0, 1.0e6, &mut tb).unwrap();
    for (s, h) in sums.iter().zip(hists.iter_mut()) {
        let mut x = BulkStatistics {
            summary: Some(&mut total_s),
            histogram: Some(&mut total_h),
            ..Default::default()
        };
        let mut sc = *s;
        let y = BulkStatistics {
            summary: Some(&mut sc),
            histogram: Some(h),
            ..Default::default()
        };
        merge_statistics(&mut x, &y).unwrap();
    }
    assert_eq!(total_s.count(), whole.count());
    assert_eq!(total_s.failed(), whole.failed());
    assert_eq!(total_s.min(), whole.min());
    assert_eq!(total_s.max(), whole.max());
    assert_eq!(total_h.counts(), hw.counts());
    assert!(total_h.quantile_bounds(0.5).is_some());
}

#[test]
fn merge_of_other_parts_is_refused_and_changes_nothing() {
    let mut a = RunningSummary::new();
    let mut x = BulkStatistics {
        summary: Some(&mut a),
        ..Default::default()
    };
    let y = BulkStatistics::default();
    assert_eq!(
        merge_statistics(&mut x, &y),
        Err(CallError::StatisticsShape)
    );
}

#[test]
fn all_failed_and_zero_rows_invent_nothing() {
    let t = [-1.0; 5];
    let mut s = RunningSummary::new();
    run(&t, 0, &mut s);
    assert_eq!((s.count(), s.failed()), (0, 5));
    assert_eq!((s.mean(), s.min(), s.max()), (None, None, None));
    let mut z = RunningSummary::new();
    run(&[], 0, &mut z);
    assert_eq!((z.count(), z.failed()), (0, 0));
    assert_eq!((z.mean(), z.min(), z.max()), (None, None, None));
}

#[test]
fn bad_group_and_bad_count_fail_before_any_write() {
    let t = [300.0, 310.0];
    let mut sums = [RunningSummary::new(); 2];
    let mut p = [7.0; 2];
    let mut st = [0; 2];
    let mut stats = [BulkStatistics {
        groups: Some(Groups {
            ids: &[0, 2],
            summaries: &mut sums,
        }),
        ..Default::default()
    }];
    let r = call_batch_stats(id(), &[&t], &mut [Some(&mut p)], &mut st, 0, &mut stats);
    assert!(matches!(r, Err(CallError::Statistics(_))));
    assert_eq!(p, [7.0; 2]);
    let mut two = [BulkStatistics::default(), BulkStatistics::default()];
    let r = call_batch_stats(id(), &[&t], &mut [None], &mut st, 0, &mut two);
    assert_eq!(
        r,
        Err(CallError::StatisticsCount {
            expected: 1,
            got: 2
        })
    );
}
