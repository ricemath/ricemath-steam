package com.ricemath.steam;

import java.lang.reflect.Method;
import java.lang.reflect.Modifier;

/** Replays tests/data/uncertain_reference.tsv through the Measured overloads. */
public final class UncertainReferenceTest {
    private UncertainReferenceTest() {
    }

    private static String camel(String snake) {
        StringBuilder b = new StringBuilder();
        boolean up = false;
        for (char c : snake.toCharArray()) {
            if (c == '_') {
                up = true;
            } else {
                b.append(up ? Character.toUpperCase(c) : c);
                up = false;
            }
        }
        return b.toString();
    }

    private static Method find(String name, int arity) {
        for (Method m : Steam.class.getMethods()) {
            if (m.getName().equals(name) && Modifier.isStatic(m.getModifiers()) && m.getParameterCount() == arity
                    && m.getParameterTypes()[0] == Measured.class) {
                return m;
            }
        }
        throw new AssertionError("no Measured overload: " + name + "/" + arity);
    }

    private static UncertainResult[] outputs(Object r) {
        if (r instanceof UncertainState u) {
            return new UncertainResult[] {u.p(), u.t(), u.rho(), u.v(), u.u(), u.h(), u.s(), u.cp(), u.cv(), u.w()};
        }
        if (r instanceof UncertainResult[] a) {
            return a;
        }
        return new UncertainResult[] {(UncertainResult) r};
    }

    private static boolean near(double a, double b, double scale) {
        return Math.abs(a - b) <= 1e-9 * Math.max(Math.abs(a), Math.abs(b)) + 1e-14 * (1.0 + Math.abs(scale));
    }

    /**
     * Runs the test.
     *
     * @param args not used
     * @throws Exception when a check fails
     */
    public static void main(String[] args) throws Exception {
        int rows = 0;
        for (String line : Check.text("tests/data/uncertain_reference.tsv").split("\n")) {
            if (line.isEmpty() || line.startsWith("#")) {
                continue;
            }
            String[] c = line.split("\t");
            String[] xs = c[1].split(",");
            Object[] in = new Object[xs.length];
            for (int i = 0; i < xs.length; i++) {
                in[i] = Measured.exact(Double.parseDouble(xs[i]));
            }
            String name = c[0].equals("conductivity_background") ? "thermalConductivityBackground" : camel(c[0]);
            Object r;
            try {
                r = find(name, xs.length).invoke(null, in);
            } catch (java.lang.reflect.InvocationTargetException e) {
                throw new AssertionError(line + ": " + e.getCause(), e.getCause());
            }
            UncertainResult out = outputs(r)[Integer.parseInt(c[2])];
            Check.require(out.isAvailable(), line + ": unavailable");
            double value = out.value();
            Check.require(near(value, Double.parseDouble(c[3]), 0.0), line + ": value " + value);
            double[] g = out.gradient();
            Check.require(g.length == c.length - 4, line + ": gradient length " + g.length);
            for (int i = 0; i < g.length; i++) {
                double w = Double.parseDouble(c[4 + i]);
                Check.require(near(g[i], w, value), line + ": gradient " + g[i] + ", want " + w);
            }
            Check.require(out.stdDev() == 0.0, line + ": stdDev of exact inputs");
            rows++;
        }
        Check.require(rows > 250, "rows: " + rows);
        System.out.println("UncertainReferenceTest ok " + rows);
    }
}
