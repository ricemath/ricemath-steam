package com.ricemath.steam;

import java.lang.foreign.Arena;
import java.lang.foreign.MemoryLayout;
import java.lang.foreign.MemorySegment;
import java.lang.foreign.ValueLayout;
import java.lang.invoke.MethodHandle;
import java.util.concurrent.atomic.AtomicLong;

/** The bulk call: one call into the C library for a whole column. */
final class Bulk {
    private static final AtomicLong CALLS = new AtomicLong();

    private Bulk() {
    }

    static int functionCount() {
        return call("rm_steam_function_count");
    }

    static long calls() {
        return CALLS.get();
    }

    private static int call(String symbol, Object... args) {
        MemoryLayout[] layouts = new MemoryLayout[args.length];
        for (int i = 0; i < args.length; i++) {
            layouts[i] = args[i] instanceof Integer ? ValueLayout.JAVA_INT
                    : args[i] instanceof Long ? ValueLayout.JAVA_LONG : ValueLayout.ADDRESS;
        }
        MethodHandle h = Steam.bulkHandle(symbol, layouts);
        try {
            return (int) h.invokeWithArguments(args);
        } catch (RuntimeException | Error e) {
            throw e;
        } catch (Throwable e) {
            throw new IllegalStateException(e);
        }
    }

    static int callStatsMerge(MemorySegment target, MemorySegment other) {
        return call("rm_steam_stats_merge", target, other);
    }

    static BulkResult run(String name, double[][] columns) {
        BulkStatsResult r = run(name, columns, null);
        return new BulkResult(r.outputs(), r.status());
    }

    /** One call; with options the call is rm_steam_call_batch_stats, without it rm_steam_call_batch. */
    static BulkStatsResult run(String name, double[][] columns, BulkStatistics.Options options) {
        try (Arena arena = Arena.ofConfined()) {
            int id = call("rm_steam_function_id", arena.allocateFrom(name));
            if (id < 0) {
                throw new IllegalArgumentException("unknown bulk function: " + name);
            }
            MemorySegment shape = arena.allocate(16, 8);
            if (call("rm_steam_function_shape", id, shape, shape.asSlice(8)) != 0) {
                throw new IllegalArgumentException("no shape for bulk function: " + name);
            }
            int nIn = (int) shape.get(ValueLayout.JAVA_LONG, 0);
            int nOut = (int) shape.get(ValueLayout.JAVA_LONG, 8);
            if (columns.length != nIn) {
                throw new IllegalArgumentException(name + " takes " + nIn + " columns, got " + columns.length);
            }
            int rows = 0;
            boolean allOne = true;
            for (double[] c : columns) {
                if (c.length != 1) {
                    allOne = false;
                    rows = Math.max(rows, c.length);
                }
            }
            if (rows == 0 && allOne) {
                rows = 1;
            }
            MemorySegment inputs = arena.allocate(8L * Math.max(nIn, 1), 8);
            MemorySegment lens = arena.allocate(8L * Math.max(nIn, 1), 8);
            for (int i = 0; i < nIn; i++) {
                MemorySegment col = arena.allocate(8L * Math.max(columns[i].length, 1), 8);
                MemorySegment.copy(columns[i], 0, col, ValueLayout.JAVA_DOUBLE, 0, columns[i].length);
                inputs.setAtIndex(ValueLayout.ADDRESS, i, col);
                lens.setAtIndex(ValueLayout.JAVA_LONG, i, columns[i].length);
            }
            MemorySegment out = arena.allocate(8L * Math.max((long) nOut * rows, 1), 8);
            MemorySegment outputs = arena.allocate(8L * Math.max(nOut, 1), 8);
            boolean keep = options == null || options.values();
            for (int k = 0; k < nOut; k++) {
                outputs.setAtIndex(ValueLayout.ADDRESS, k, out.asSlice(8L * k * rows));
            }
            MemorySegment status = arena.allocate(4L * Math.max(rows, 1), 4);
            CALLS.incrementAndGet();
            BulkStatistics.Memory mem = options == null ? null : BulkStatistics.request(arena, options);
            int rc = mem == null
                    ? call("rm_steam_call_batch", id, (long) rows, inputs, lens, outputs, status)
                    : call("rm_steam_call_batch_stats", id, (long) rows, inputs, lens,
                            keep ? outputs : MemorySegment.NULL, status, mem.stats);
            if (rc != 0) {
                throw new IllegalArgumentException("bulk call " + name + " failed with code " + rc
                        + " (-3: a length is not the rows and not 1; -5: bad statistics options)");
            }
            double[][] result = new double[keep ? nOut : 0][rows];
            for (int k = 0; k < result.length; k++) {
                MemorySegment.copy(out, ValueLayout.JAVA_DOUBLE, 8L * k * rows, result[k], 0, rows);
            }
            int[] codes = new int[rows];
            MemorySegment.copy(status, ValueLayout.JAVA_INT, 0, codes, 0, rows);
            BulkStatistics stats = mem == null ? null : BulkStatistics.read(mem, options.histogram() != null);
            return new BulkStatsResult(result, codes, stats);
        }
    }
}
