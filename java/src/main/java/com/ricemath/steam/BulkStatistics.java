package com.ricemath.steam;

import java.lang.foreign.Arena;
import java.lang.foreign.MemorySegment;
import java.lang.foreign.ValueLayout;
import java.util.ArrayList;
import java.util.Arrays;
import java.util.List;

/**
 * The statistics of one bulk call, with named fields and {@link #merge}. The library calculates them
 * inside the call; nothing is calculated in Java.
 *
 * @param summary the summary of all rows of the result column
 * @param limits for each limit, the rows below it and at or above it
 * @param histogram the histogram, or null when none was asked for
 * @param groups one summary for each group number from 0
 * @param shape the shape of the call, kept for the merge
 */
public record BulkStatistics(Summary summary, List<LimitCount> limits, Histogram histogram, List<Summary> groups,
        Shape shape) {

    /** The size of rm_steam_summary in bytes. */
    static final long SUMMARY = 184;
    /** The size of rm_steam_bulk_stats in bytes. */
    static final long STATS = 320;
    private static final int MAX_LIMITS = 16;
    private static final int MAX_GROUPS = 64;

    /**
     * Count, failed rows, mean, deviation, smallest and largest value of a set of rows.
     *
     * @param count the rows with a value
     * @param failed the rows that failed
     * @param mean the mean, or NaN when no row has a value
     * @param variance the sample variance, or NaN with fewer than two values
     * @param stdDev the standard deviation, or NaN with fewer than two values
     * @param min the row and the value of the smallest result, or null
     * @param max the row and the value of the largest result, or null
     * @param raw the library record of this summary (private state for the merge)
     */
    public record Summary(long count, long failed, double mean, double variance, double stdDev, RowValue min,
            RowValue max, byte[] raw) {
    }

    /**
     * A row and the value of that row.
     *
     * @param row the row
     * @param value the value
     */
    public record RowValue(long row, double value) {
    }

    /**
     * The counts of one limit.
     *
     * @param limit the limit
     * @param below the rows below the limit
     * @param atOrAbove the rows at or above the limit
     */
    public record LimitCount(double limit, long below, long atOrAbove) {
    }

    /**
     * The histogram of a call.
     *
     * @param low the low edge
     * @param high the high edge
     * @param counts the count of each bin
     * @param below the rows below the low edge
     * @param above the rows at or above the high edge
     */
    public record Histogram(double low, double high, long[] counts, long below, long above) {
    }

    /**
     * What to ask for. A value with nothing set asks for no statistics.
     *
     * @param summary true to ask for the summary
     * @param limits up to 16 limits, or null
     * @param histogram the histogram shape, or null
     * @param groups one group number (0 to 63) for each row of the whole table, or null
     * @param values false to leave the result columns out
     * @param column the result column of the statistics
     * @param firstRow the row number of the first row of this call
     */
    public record Options(boolean summary, double[] limits, HistogramSpec histogram, int[] groups, boolean values,
            int column, long firstRow) {
        /**
         * No statistics; the result columns are kept.
         *
         * @return the options
         */
        public static Options none() {
            return new Options(false, null, null, null, true, 0, 0);
        }

        /**
         * Returns these options with the summary asked for.
         *
         * @return the new options
         */
        public Options withSummary() {
            return new Options(true, limits, histogram, groups, values, column, firstRow);
        }

        /**
         * Returns these options with the limits set.
         *
         * @param l the limits
         * @return the new options
         */
        public Options withLimits(double... l) {
            return new Options(summary, l, histogram, groups, values, column, firstRow);
        }

        /**
         * Returns these options with a histogram.
         *
         * @param low the low edge
         * @param high the high edge
         * @param bins the number of bins
         * @return the new options
         */
        public Options withHistogram(double low, double high, int bins) {
            return new Options(summary, limits, new HistogramSpec(low, high, bins), groups, values, column, firstRow);
        }

        /**
         * Returns these options with group numbers.
         *
         * @param g the group numbers
         * @return the new options
         */
        public Options withGroups(int... g) {
            return new Options(summary, limits, histogram, g, values, column, firstRow);
        }

        /**
         * Returns these options with the columns kept or left out.
         *
         * @param keep true to keep the columns
         * @return the new options
         */
        public Options withValues(boolean keep) {
            return new Options(summary, limits, histogram, groups, keep, column, firstRow);
        }

        /**
         * Returns these options with the result column.
         *
         * @param c the column
         * @return the new options
         */
        public Options withColumn(int c) {
            return new Options(summary, limits, histogram, groups, values, c, firstRow);
        }

        /**
         * Returns these options with the first row.
         *
         * @param r the row
         * @return the new options
         */
        public Options withFirstRow(long r) {
            return new Options(summary, limits, histogram, groups, values, column, r);
        }
    }

    /**
     * The shape of a histogram.
     *
     * @param low the low edge
     * @param high the high edge
     * @param bins the number of bins
     */
    public record HistogramSpec(double low, double high, int bins) {
    }

    /**
     * The shape and the first rows of a statistics value, kept for the merge.
     *
     * @param column the result column
     * @param firstRow the first row
     * @param hasHistogram true when a histogram was asked for
     * @param bins the number of bins
     */
    public record Shape(long column, long firstRow, boolean hasHistogram, int bins) {
    }

    /** The memory of one call: the structure and its arrays. */
    static final class Memory {
        final MemorySegment stats;
        final MemorySegment limits;
        final MemorySegment below;
        final MemorySegment above;
        final MemorySegment counts;
        final MemorySegment ids;
        final MemorySegment groups;
        final int nLimits;
        final int nGroups;
        final int bins;

        Memory(Arena a, int nLimits, int nIds, int nGroups, int bins) {
            this.nLimits = nLimits;
            this.nGroups = nGroups;
            this.bins = bins;
            stats = a.allocate(STATS, 8);
            limits = a.allocate(8L * Math.max(nLimits, 1), 8);
            below = a.allocate(8L * Math.max(nLimits, 1), 8);
            above = a.allocate(8L * Math.max(nLimits, 1), 8);
            counts = a.allocate(8L * Math.max(bins, 1), 8);
            ids = a.allocate(4L * Math.max(nIds, 1), 4);
            groups = a.allocate(SUMMARY * Math.max(nGroups, 1), 8);
            stats.set(ValueLayout.JAVA_LONG, 0, STATS);
            stats.set(ValueLayout.ADDRESS, 208 + 8, limits);
            stats.set(ValueLayout.ADDRESS, 224, below);
            stats.set(ValueLayout.ADDRESS, 232, above);
            stats.set(ValueLayout.ADDRESS, 264, counts);
            stats.set(ValueLayout.ADDRESS, 296, ids);
            stats.set(ValueLayout.ADDRESS, 312, groups);
            stats.set(ValueLayout.JAVA_LONG, 208, nLimits);
            stats.set(ValueLayout.JAVA_LONG, 240, bins);
            stats.set(ValueLayout.JAVA_LONG, 288, nGroups);
            stats.set(ValueLayout.JAVA_LONG, 304, nIds);
        }
    }

    static Memory request(Arena a, Options o) {
        double[] limits = o.limits() == null ? new double[0] : o.limits();
        if (limits.length > MAX_LIMITS) {
            throw new IllegalArgumentException("at most " + MAX_LIMITS + " limits");
        }
        int bins = 0;
        double low = 0;
        double high = 0;
        if (o.histogram() != null) {
            bins = o.histogram().bins();
            low = o.histogram().low();
            high = o.histogram().high();
            if (bins < 1 || !(low < high)) {
                throw new IllegalArgumentException("the histogram needs low < high and at least 1 bin");
            }
        }
        int[] ids = o.groups() == null ? new int[0] : o.groups();
        int nGroups = 0;
        for (int g : ids) {
            if (g < 0 || g >= MAX_GROUPS) {
                throw new IllegalArgumentException("group numbers are 0 to " + (MAX_GROUPS - 1));
            }
            nGroups = Math.max(nGroups, g + 1);
        }
        if (o.column() < 0 || o.firstRow() < 0) {
            throw new IllegalArgumentException("column and firstRow must not be negative");
        }
        Memory m = new Memory(a, limits.length, ids.length, nGroups, bins);
        m.stats.set(ValueLayout.JAVA_LONG, 8, o.column());
        m.stats.set(ValueLayout.JAVA_LONG, 16, o.firstRow());
        m.stats.set(ValueLayout.JAVA_DOUBLE, 248, low);
        m.stats.set(ValueLayout.JAVA_DOUBLE, 256, high);
        MemorySegment.copy(limits, 0, m.limits, ValueLayout.JAVA_DOUBLE, 0, limits.length);
        MemorySegment.copy(ids, 0, m.ids, ValueLayout.JAVA_INT, 0, ids.length);
        return m;
    }

    private static Summary summaryAt(MemorySegment s, long at) {
        byte[] raw = new byte[(int) SUMMARY];
        MemorySegment.copy(s, ValueLayout.JAVA_BYTE, at, raw, 0, raw.length);
        boolean hasMin = s.get(ValueLayout.JAVA_INT, at + 48) != 0;
        boolean hasMax = s.get(ValueLayout.JAVA_INT, at + 52) != 0;
        return new Summary(s.get(ValueLayout.JAVA_LONG, at + 8), s.get(ValueLayout.JAVA_LONG, at + 16),
                s.get(ValueLayout.JAVA_DOUBLE, at + 24), s.get(ValueLayout.JAVA_DOUBLE, at + 32),
                s.get(ValueLayout.JAVA_DOUBLE, at + 40),
                hasMin ? new RowValue(s.get(ValueLayout.JAVA_LONG, at + 56), s.get(ValueLayout.JAVA_DOUBLE, at + 64)) : null,
                hasMax ? new RowValue(s.get(ValueLayout.JAVA_LONG, at + 72), s.get(ValueLayout.JAVA_DOUBLE, at + 80)) : null,
                raw);
    }

    static BulkStatistics read(Memory m, boolean hasHistogram) {
        MemorySegment s = m.stats;
        List<LimitCount> limits = new ArrayList<>();
        for (int k = 0; k < m.nLimits; k++) {
            limits.add(new LimitCount(m.limits.getAtIndex(ValueLayout.JAVA_DOUBLE, k),
                    m.below.getAtIndex(ValueLayout.JAVA_LONG, k), m.above.getAtIndex(ValueLayout.JAVA_LONG, k)));
        }
        Histogram h = null;
        if (hasHistogram) {
            long[] c = new long[m.bins];
            MemorySegment.copy(m.counts, ValueLayout.JAVA_LONG, 0, c, 0, c.length);
            h = new Histogram(s.get(ValueLayout.JAVA_DOUBLE, 248), s.get(ValueLayout.JAVA_DOUBLE, 256), c,
                    s.get(ValueLayout.JAVA_LONG, 272), s.get(ValueLayout.JAVA_LONG, 280));
        }
        List<Summary> groups = new ArrayList<>();
        for (int k = 0; k < m.nGroups; k++) {
            groups.add(summaryAt(m.groups, k * SUMMARY));
        }
        return new BulkStatistics(summaryAt(s, 24), List.copyOf(limits), h, List.copyOf(groups),
                new Shape(s.get(ValueLayout.JAVA_LONG, 8), s.get(ValueLayout.JAVA_LONG, 16), hasHistogram, m.bins));
    }

    private Memory load(Arena a) {
        Memory m = new Memory(a, limits.size(), 0, groups.size(), shape.bins());
        m.stats.set(ValueLayout.JAVA_LONG, 8, shape.column());
        m.stats.set(ValueLayout.JAVA_LONG, 16, shape.firstRow());
        MemorySegment.copy(summary.raw(), 0, m.stats, ValueLayout.JAVA_BYTE, 24, (int) SUMMARY);
        for (int k = 0; k < limits.size(); k++) {
            m.limits.setAtIndex(ValueLayout.JAVA_DOUBLE, k, limits.get(k).limit());
            m.below.setAtIndex(ValueLayout.JAVA_LONG, k, limits.get(k).below());
            m.above.setAtIndex(ValueLayout.JAVA_LONG, k, limits.get(k).atOrAbove());
        }
        if (histogram != null) {
            m.stats.set(ValueLayout.JAVA_DOUBLE, 248, histogram.low());
            m.stats.set(ValueLayout.JAVA_DOUBLE, 256, histogram.high());
            m.stats.set(ValueLayout.JAVA_LONG, 272, histogram.below());
            m.stats.set(ValueLayout.JAVA_LONG, 280, histogram.above());
            MemorySegment.copy(histogram.counts(), 0, m.counts, ValueLayout.JAVA_LONG, 0, histogram.counts().length);
        }
        for (int k = 0; k < groups.size(); k++) {
            MemorySegment.copy(groups.get(k).raw(), 0, m.groups, ValueLayout.JAVA_BYTE, k * SUMMARY, (int) SUMMARY);
        }
        return m;
    }

    /**
     * Joins the statistics of two parts of equal shape (the same limits, histogram edges and bins, and
     * groups). The library does the arithmetic. The result equals the statistics of one call over all
     * rows, up to the last bits of the mean and the deviation.
     *
     * @param other the statistics of the other part
     * @return the statistics of both parts
     * @throws IllegalArgumentException the shapes differ
     */
    public BulkStatistics merge(BulkStatistics other) {
        try (Arena a = Arena.ofConfined()) {
            Memory x = load(a);
            Memory y = other.load(a);
            int rc = Bulk.callStatsMerge(x.stats, y.stats);
            if (rc != 0) {
                throw new IllegalArgumentException("statistics cannot be merged (code " + rc + "): the shapes differ");
            }
            return read(x, shape.hasHistogram());
        }
    }

    @Override
    public boolean equals(Object o) {
        return o instanceof BulkStatistics b && summary.count() == b.summary.count()
                && Arrays.equals(summary.raw(), b.summary.raw());
    }

    @Override
    public int hashCode() {
        return Arrays.hashCode(summary.raw());
    }
}
