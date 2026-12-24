package com.ricemath.steam;

import java.lang.foreign.Arena;
import java.lang.foreign.MemorySegment;
import java.lang.foreign.ValueLayout;
import java.util.ArrayList;
import java.util.LinkedHashSet;
import java.util.List;

/** The core of the uncertain calls: variance, limit check, seam check and the C propagate call. */
@SuppressWarnings("restricted")
public final class Propagate {
    private static final System.Logger LOG = System.getLogger("com.ricemath.steam");
    private static final double CORNER_RATIO = 0.01;
    private static final double NEAR_LIMIT_SIGMAS = 2.0;

    private Propagate() {
    }

    /**
     * Computes the std_dev: sqrt of the sum over i and j of g[i] g[j] u[i] u[j] r[i][j].
     *
     * @param gradient the gradient
     * @param stdDevs the std_devs of the inputs
     * @param corr the correlation matrix, or null for the identity
     * @return the std_dev of the output
     */
    public static double stdDev(double[] gradient, double[] stdDevs, double[][] corr) {
        int n = gradient.length;
        if (stdDevs.length != n || corr != null && corr.length != n) {
            throw new SteamException(ErrorKind.INVALID_INPUT, "std_dev", "length differs from the gradient");
        }
        double sum = 0.0;
        for (int i = 0; i < n; i++) {
            if (!(stdDevs[i] >= 0.0) || Double.isInfinite(stdDevs[i])) {
                throw new SteamException(ErrorKind.INVALID_STD_DEV, "std_dev",
                        "std_dev must be finite and not negative");
            }
            for (int j = 0; j < n; j++) {
                double r = corr == null ? (i == j ? 1.0 : 0.0) : corr[i][j];
                sum += gradient[i] * gradient[j] * stdDevs[i] * stdDevs[j] * r;
            }
        }
        return Math.sqrt(Math.max(sum, 0.0));
    }

    /**
     * Builds a result from a value, a gradient and the inputs, with the limit check.
     *
     * @param value the nominal output value
     * @param gradient the gradient by input
     * @param inputs the nominal values and std_devs of the inputs
     * @param corr the correlation matrix, or null for the identity
     * @param lo the lower limit of each input
     * @param hi the upper limit of each input
     * @param names the name of each input
     * @return the result, with a near_limit warning when an input is within 2 std_dev of a limit
     * @throws SteamException when a nominal input is outside its range
     */
    public static UncertainResult result(double value, double[] gradient, Measured[] inputs, double[][] corr,
            double[] lo, double[] hi, String[] names) {
        double[] u = new double[inputs.length];
        List<String> warnings = new ArrayList<>();
        for (int i = 0; i < inputs.length; i++) {
            u[i] = inputs[i].stdDev();
            double x = inputs[i].value();
            if (!(x >= lo[i] && x <= hi[i])) {
                throw new SteamException(ErrorKind.OUT_OF_RANGE, names[i],
                        "outside the range " + lo[i] + " to " + hi[i]);
            }
            if (x - NEAR_LIMIT_SIGMAS * u[i] < lo[i] || x + NEAR_LIMIT_SIGMAS * u[i] > hi[i]) {
                warnings.add("near_limit: " + names[i]);
            }
        }
        if (!warnings.isEmpty()) {
            LOG.log(System.Logger.Level.WARNING, String.join("; ", warnings));
        }
        return UncertainResult.available(value, stdDev(gradient, u, corr), gradient, warnings);
    }

    /**
     * Applies the seam check to an output.
     *
     * @param r the result of the side that holds the full gradient
     * @param step the absolute value step s at the seam
     * @return a corner (s at most 0.01 u) gives std_dev u + s and a gradient scaled by (u + s) / u;
     *     a jump gives an unavailable output
     */
    public static UncertainResult seam(UncertainResult r, double step) {
        double u = r.stdDev();
        double s = Math.abs(step);
        if (s <= CORNER_RATIO * u) {
            double f = u > 0.0 ? (u + s) / u : 1.0;
            double[] g = r.gradient();
            for (int i = 0; i < g.length; i++) {
                g[i] *= f;
            }
            return UncertainResult.available(r.value(), u + s, g, r.warnings());
        }
        List<String> w = new ArrayList<>(r.warnings());
        w.add("seam: jump");
        return UncertainResult.unavailable("jump at a seam: step " + s + " is more than 0.01 std_dev " + u, w);
    }

    /**
     * Checks that a function keeps at least one output.
     *
     * @param outputs the outputs
     * @throws SteamException when no output is available
     */
    public static void requireOutput(UncertainResult... outputs) {
        for (UncertainResult o : outputs) {
            if (o.isAvailable()) {
                return;
            }
        }
        throw new SteamException(ErrorKind.NO_VALUE, "", "no output is available at the seam");
    }

    /**
     * Calls a C function that ends in _propagate.
     *
     * @param cName the name of the C function
     * @param values the nominal inputs
     * @param stdDevs the std_devs of the inputs
     * @param corr the correlation matrix, or null for the identity
     * @param outputs the number of outputs
     * @param names the name of each input, used in warnings, or null
     * @return one result for each output
     * @throws SteamException when the library rejects the call, or no output is left
     */
    public static UncertainResult[] call(String cName, double[] values, double[] stdDevs, double[][] corr,
            int outputs, String[] names) {
        int n = values.length;
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment v = arena.allocateFrom(ValueLayout.JAVA_DOUBLE, values);
            MemorySegment sd = arena.allocateFrom(ValueLayout.JAVA_DOUBLE, stdDevs);
            MemorySegment c = MemorySegment.NULL;
            if (corr != null) {
                double[] flat = new double[n * n];
                for (int i = 0; i < n; i++) {
                    System.arraycopy(corr[i], 0, flat, i * n, n);
                }
                c = arena.allocateFrom(ValueLayout.JAVA_DOUBLE, flat);
            }
            MemorySegment ov = arena.allocate(8L * outputs, 8);
            MemorySegment os = arena.allocate(8L * outputs, 8);
            MemorySegment on = arena.allocate(4L * outputs, 4);
            MemorySegment og = arena.allocate(8L * outputs * n, 8);
            Steam.propagateCall(cName, arena, new MemorySegment[] {v, sd, c, ov, os, on, og, Steam.newDetail(arena)});
            UncertainResult[] out = new UncertainResult[outputs];
            LinkedHashSet<String> logged = new LinkedHashSet<>();
            for (int k = 0; k < outputs; k++) {
                int note = on.getAtIndex(ValueLayout.JAVA_INT, k);
                int kind = note & 255;
                int pos = (note >> 8) - 1;
                List<String> w = new ArrayList<>();
                if (kind == 1) {
                    String who = pos >= 0 && pos < n ? (names != null ? names[pos] : "input " + pos) : "input";
                    w.add("near_limit: " + who);
                    logged.add(w.get(0));
                }
                if (kind == 2) {
                    out[k] = UncertainResult.unavailable("jump at a seam", w);
                    continue;
                }
                double[] g = new double[n];
                for (int i = 0; i < n; i++) {
                    g[i] = og.getAtIndex(ValueLayout.JAVA_DOUBLE, (long) k * n + i);
                }
                out[k] = UncertainResult.available(ov.getAtIndex(ValueLayout.JAVA_DOUBLE, k),
                        os.getAtIndex(ValueLayout.JAVA_DOUBLE, k), g, w);
            }
            if (!logged.isEmpty()) {
                LOG.log(System.Logger.Level.WARNING, String.join("; ", logged));
            }
            requireOutput(out);
            return out;
        }
    }
}
