package com.ricemath.steam;

import java.util.Arrays;

/** Bulk statistics: the second function with an options value; the library calculates them. */
public final class BulkStatsTest {
    private BulkStatsTest() {
    }

    private static boolean same(double a, double b) {
        return Double.doubleToLongBits(a) == Double.doubleToLongBits(b);
    }

    private static boolean close(double a, double b) {
        return Math.abs(a - b) <= 1e-12 * Math.max(1, Math.abs(b));
    }

    private static double[] temps(int n) {
        double[] t = new double[n];
        for (int i = 0; i < n; i++) {
            t[i] = 270 + 0.5 * i;
        }
        return t;
    }

    /** Scenario: the statistics of the reference rows agree with the plain results. */
    static void agreeWithPlainResults() {
        double[] x = temps(800);
        int[] ids = new int[x.length];
        for (int i = 0; i < ids.length; i++) {
            ids[i] = i % 3;
        }
        BulkStatistics.Options o = BulkStatistics.Options.none().withSummary().withLimits(0.1, 1)
                .withHistogram(0, 20, 4).withGroups(ids);
        BulkStatsResult r = Steam.bulkStats("saturation_pressure", o, x);
        long count = 0;
        long failed = 0;
        double min = Double.POSITIVE_INFINITY;
        double max = Double.NEGATIVE_INFINITY;
        double sum = 0;
        BulkResult plainRows = Steam.bulk("saturation_pressure", x);
        for (int i = 0; i < x.length; i++) {
            if (plainRows.status()[i] != 0) {
                failed++;
                continue;
            }
            double p = plainRows.outputs()[0][i];
            count++;
            sum += p;
            min = Math.min(min, p);
            max = Math.max(max, p);
        }
        BulkStatistics.Summary s = r.statistics().summary();
        Check.require(failed > 0, "the rows must have failed rows");
        Check.require(s.count() == count && s.failed() == failed && same(s.min().value(), min)
                && same(s.max().value(), max) && close(s.mean(), sum / count), "summary differs");
        Check.require(r.statistics().limits().size() == 2
                && r.statistics().limits().get(0).below() + r.statistics().limits().get(0).atOrAbove() == count,
                "limits differ");
        BulkStatistics.Histogram h = r.statistics().histogram();
        Check.require(h.counts().length == 4 && Arrays.stream(h.counts()).sum() + h.below() + h.above() == count,
                "histogram differs");
        Check.require(r.statistics().groups().size() == 3, "groups differ");
        BulkResult plain = Steam.bulk("saturation_pressure", x);
        for (int i = 0; i < x.length; i++) {
            Check.require(same(plain.outputs()[0][i], r.outputs()[0][i]) && plain.status()[i] == r.status()[i],
                    "row " + i + " differs from bulk");
        }
    }

    /** Scenario: named fields, values: false, one call into the C library. */
    static void namedFieldsNoValuesOneCall() {
        double[] x = {300, 350, 400};
        double[] plain = Steam.bulk("saturation_pressure", x).outputs()[0];
        long before = Steam.bulkCalls();
        BulkStatsResult r = Steam.bulkStats("saturation_pressure",
                BulkStatistics.Options.none().withSummary().withValues(false), x);
        Check.require(Steam.bulkCalls() - before == 1, "more than one call into the C library");
        BulkStatistics.Summary s = r.statistics().summary();
        Check.require(r.outputs().length == 0 && s.count() == 3 && s.failed() == 0, "counts differ");
        Check.require(s.min().row() == 0 && s.max().row() == 2
                && same(s.min().value(), plain[0]) && same(s.max().value(), plain[2]) && !Double.isNaN(s.stdDev()), "extremes differ");
        Check.require(r.statistics().histogram() == null && r.statistics().limits().isEmpty()
                && r.statistics().groups().isEmpty(), "unasked statistics are present");
    }

    /** Scenario: merge of two parts equals the statistics of the joined input. */
    static void merge() {
        double[] x = temps(600);
        BulkStatistics.Options o = BulkStatistics.Options.none().withSummary().withLimits(1).withHistogram(0, 20, 5);
        BulkStatistics w = Steam.bulkStats("saturation_pressure", o, x).statistics();
        BulkStatistics a = Steam.bulkStats("saturation_pressure", o, Arrays.copyOfRange(x, 0, 250)).statistics();
        BulkStatistics b = Steam.bulkStats("saturation_pressure", o.withFirstRow(250),
                Arrays.copyOfRange(x, 250, 600)).statistics();
        BulkStatistics m = a.merge(b);
        BulkStatistics.Summary s = m.summary();
        BulkStatistics.Summary t = w.summary();
        Check.require(s.count() == t.count() && s.failed() == t.failed() && same(s.min().value(), t.min().value())
                && same(s.max().value(), t.max().value()) && s.min().row() == t.min().row()
                && close(s.mean(), t.mean()) && close(s.stdDev(), t.stdDev()), "merged summary differs");
        Check.require(m.limits().equals(w.limits()) && Arrays.equals(m.histogram().counts(), w.histogram().counts())
                && m.histogram().below() == w.histogram().below(), "merged limits or histogram differ");
        BulkStatistics other = Steam.bulkStats("saturation_pressure",
                BulkStatistics.Options.none().withSummary().withLimits(1, 2), x).statistics();
        try {
            a.merge(other);
        } catch (IllegalArgumentException e) {
            return;
        }
        throw new AssertionError("different shapes were merged");
    }

    /** Scenario: all-failed rows, bad options, and the plain call with no statistics. */
    static void allFailedAndBadOptions() {
        BulkStatistics.Summary s = Steam.bulkStats("saturation_pressure", BulkStatistics.Options.none().withSummary(),
                new double[] {-1, -2}).statistics().summary();
        Check.require(s.count() == 0 && s.failed() == 2 && s.min() == null && Double.isNaN(s.mean()), "all-failed differs");
        BulkStatistics.Options[] bad = {
            BulkStatistics.Options.none().withLimits(new double[17]),
            BulkStatistics.Options.none().withHistogram(1, 1, 2),
            BulkStatistics.Options.none().withGroups(64),
            BulkStatistics.Options.none().withColumn(-1),
        };
        for (BulkStatistics.Options o : bad) {
            try {
                Steam.bulkStats("saturation_pressure", o, new double[] {300});
                throw new AssertionError("bad options accepted");
            } catch (IllegalArgumentException e) {
                continue;
            }
        }
        double[] x = temps(100);
        BulkResult a = Steam.bulk("saturation_pressure", x);
        BulkStatsResult b = Steam.bulkStats("saturation_pressure", BulkStatistics.Options.none(), x);
        for (int i = 0; i < x.length; i++) {
            Check.require(same(a.outputs()[0][i], b.outputs()[0][i]), "same bits, row " + i);
        }
    }

    public static void main(String[] args) {
        agreeWithPlainResults();
        namedFieldsNoValuesOneCall();
        merge();
        allFailedAndBadOptions();
        System.out.println("java bulk statistics ok");
    }
}
