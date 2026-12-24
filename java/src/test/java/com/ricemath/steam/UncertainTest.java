package com.ricemath.steam;

import java.util.ArrayList;
import java.util.List;
import java.util.logging.Handler;
import java.util.logging.Level;
import java.util.logging.LogRecord;
import java.util.logging.Logger;

/** Measured, the result record and the Propagate core. */
public final class UncertainTest {
    private UncertainTest() {
    }

    private static SteamException caught(Runnable r) {
        try {
            r.run();
        } catch (SteamException e) {
            return e;
        }
        throw new AssertionError("no exception");
    }

    /**
     * Runs the test.
     *
     * @param args not used
     * @throws Exception when a check fails
     */
    public static void main(String[] args) throws Exception {
        // Scenario: bad std_dev is rejected.
        for (double bad : new double[] {-1.0, Double.POSITIVE_INFINITY, Double.NaN}) {
            SteamException e = caught(() -> new Measured(1.0, bad));
            Check.require(e.kind() == ErrorKind.INVALID_STD_DEV && e.getMessage().contains("std_dev"), "bad: " + e);
        }
        // Scenario: exact input.
        double x = 0.1 + 0.2;
        Measured m = Measured.exact(x);
        Check.require(m.stdDev() == 0.0 && Double.doubleToRawLongBits(m.value()) == Double.doubleToRawLongBits(x),
                "exact");

        // Scenario: variance formula.
        double[] g = {2.0, -3.0};
        double[] u = {0.5, 0.25};
        double[][] r = {{1.0, 0.4}, {0.4, 1.0}};
        double want = Math.sqrt(g[0] * g[0] * u[0] * u[0] + g[1] * g[1] * u[1] * u[1]
                + 2 * g[0] * g[1] * u[0] * u[1] * 0.4);
        Check.require(Math.abs(Propagate.stdDev(g, u, r) - want) <= 1e-15, "variance with r");
        double[][] eye = {{1.0, 0.0}, {0.0, 1.0}};
        Check.require(Propagate.stdDev(g, u, null) == Propagate.stdDev(g, u, eye), "identity");
        // Scenario: all exact.
        Check.require(Propagate.stdDev(g, new double[] {0.0, 0.0}, r) == 0.0, "all exact");

        // The C call: all exact gives 0, and the matrix gives the formula.
        UncertainResult[] o = Propagate.call("rm_steam_region1_propagate", new double[] {3.0, 300.0},
                new double[] {0.0, 0.0}, null, 10, new String[] {"p", "t"});
        Check.require(o.length == 10 && o[0].stdDev() == 0.0 && o[0].gradient().length == 2, "c exact");
        UncertainResult[] a = Propagate.call("rm_steam_region1_propagate", new double[] {3.0, 300.0},
                new double[] {0.05, 2.0}, new double[][] {{1.0, 0.6}, {0.6, 1.0}}, 10, null);
        double[] ga = a[0].gradient();
        double wa = Propagate.stdDev(ga, new double[] {0.05, 2.0}, new double[][] {{1.0, 0.6}, {0.6, 1.0}});
        Check.require(Math.abs(a[0].stdDev() - wa) <= 1e-9 * Math.abs(wa), "c matches formula");

        // Scenario: near_limit warning.
        List<LogRecord> logs = new ArrayList<>();
        Handler h = new Handler() {
            @Override
            public void publish(LogRecord record) {
                logs.add(record);
            }

            @Override
            public void flush() {
            }

            @Override
            public void close() {
            }
        };
        Logger jul = Logger.getLogger("com.ricemath.steam");
        jul.addHandler(h);
        double[] lo = {0.0, 273.15};
        double[] hi = {100.0, 623.15};
        String[] names = {"p", "t"};
        UncertainResult res = Propagate.result(1.0, new double[] {1.0, 1.0},
                new Measured[] {new Measured(3.0, 0.1), new Measured(274.0, 0.5)}, null, lo, hi, names);
        Check.require(res.isAvailable() && res.warnings().size() == 1 && res.warnings().get(0).contains("t")
                && res.stdDev() > 0.0, "near_limit: " + res);
        long warned = logs.stream().filter(l -> l.getLevel() == Level.WARNING).count();
        Check.require(warned == 1, "one WARNING: " + warned);
        UncertainResult far = Propagate.result(1.0, new double[] {1.0, 1.0},
                new Measured[] {new Measured(3.0, 0.1), new Measured(300.0, 0.5)}, null, lo, hi, names);
        Check.require(far.warnings().isEmpty() && logs.size() == 1, "no warning far from limits");
        jul.removeHandler(h);
        SteamException out = caught(() -> Propagate.result(1.0, new double[] {1.0, 1.0},
                new Measured[] {new Measured(3.0, 0.1), new Measured(700.0, 0.5)}, null, lo, hi, names));
        Check.require(out.kind() == ErrorKind.OUT_OF_RANGE && out.field().equals("t"), "outside: " + out);

        // Scenario: corner and jump.
        UncertainResult base = UncertainResult.available(5.0, 2.0, new double[] {1.0, -2.0}, List.of());
        UncertainResult corner = Propagate.seam(base, 0.02);
        Check.require(corner.isAvailable() && Math.abs(corner.stdDev() - 2.02) <= 1e-15
                && Math.abs(corner.gradient()[0] - 1.01) <= 1e-15 && Math.abs(corner.gradient()[1] + 2.02) <= 1e-15,
                "corner: " + corner);
        UncertainResult jump = Propagate.seam(base, 0.5);
        Check.require(!jump.isAvailable() && !jump.reason().isEmpty(), "jump");
        SteamException un = caught(jump::stdDev);
        Check.require(un.kind() == ErrorKind.NO_VALUE && un.reason().equals(jump.reason()), "read unavailable");
        SteamException none = caught(() -> Propagate.requireOutput(jump, jump));
        Check.require(none.kind() == ErrorKind.NO_VALUE, "no output left");
        Propagate.requireOutput(jump, corner);

        // Scenario: toString shows warnings.
        Check.require(res.toString().contains("near_limit: t"), "toString: " + res);
        Check.require(ErrorKind.of(7) == ErrorKind.INVALID_STD_DEV && ErrorKind.of(8) == ErrorKind.UNCERTAIN_UNSUPPORTED,
                "kinds");
    }
}
