package com.ricemath.steam;

import java.lang.reflect.Method;
import java.lang.reflect.Modifier;
import java.util.LinkedHashMap;
import java.util.LinkedHashSet;
import java.util.Map;
import java.util.Set;

/** The Measured overloads of the plain methods. */
public final class UncertainOverloadsTest {
    private UncertainOverloadsTest() {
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

    private static boolean same(double a, double b) {
        return Double.doubleToRawLongBits(a) == Double.doubleToRawLongBits(b);
    }

    private static Method find(String name, Class<?> type, int arity, boolean extra) {
        for (Method m : Steam.class.getMethods()) {
            if (m.getName().equals(name) && Modifier.isStatic(m.getModifiers())
                    && m.getParameterCount() == arity + (extra ? 1 : 0)) {
                Class<?>[] p = m.getParameterTypes();
                boolean ok = true;
                for (int i = 0; i < arity; i++) {
                    ok &= p[i] == type;
                }
                if (ok) {
                    return m;
                }
            }
        }
        return null;
    }

    private static Object call(Method m, Object... args) throws Exception {
        try {
            return m.invoke(null, args);
        } catch (java.lang.reflect.InvocationTargetException e) {
            if (e.getCause() instanceof RuntimeException r) {
                throw r;
            }
            throw e;
        }
    }

    private static SteamException caught(java.util.concurrent.Callable<Object> c) throws Exception {
        try {
            c.call();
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
        // The plain points. Each in-scope method name is a key, in the order of the plain inputs.
        double ts = Steam.saturationTemperature(1.0);
        double hMid = (Steam.saturatedLiquid(ts).h() + Steam.saturatedVapor(ts).h()) / 2;
        double sMid = (Steam.saturatedLiquid(ts).s() + Steam.saturatedVapor(ts).s()) / 2;
        Map<String, double[]> pts = new LinkedHashMap<>();
        pts.put("region1", new double[] {3, 300});
        pts.put("region2", new double[] {1, 500});
        pts.put("region3", new double[] {500, 650});
        pts.put("region5", new double[] {1, 1500});
        pts.put("statePt", new double[] {3, 300});
        pts.put("region2Metastable", new double[] {1, 452});
        pts.put("region3Pt", new double[] {50, 700});
        pts.put("region5Ph", new double[] {1, Steam.region5(1, 1500).h()});
        pts.put("region5Ps", new double[] {1, Steam.region5(1, 1500).s()});
        pts.put("statePh", new double[] {3, Steam.statePt(3, 300).h()});
        pts.put("statePs", new double[] {3, Steam.statePt(3, 300).s()});
        pts.put("saturatedLiquid", new double[] {400});
        pts.put("saturatedVapor", new double[] {400});
        pts.put("saturatedLiquidRegion3", new double[] {640});
        pts.put("saturatedVaporRegion3", new double[] {640});
        pts.put("thermalCoefficientsPt", new double[] {3, 300});
        pts.put("region5ThermalCoefficients", new double[] {1, 1500});
        pts.put("wetPropertiesPx", new double[] {1, 0.5});
        pts.put("saturationPressure", new double[] {400});
        pts.put("saturationTemperature", new double[] {1});
        pts.put("saturationPressureSlope", new double[] {400});
        pts.put("saturationTemperatureSlope", new double[] {1});
        pts.put("vaporizationEnthalpy", new double[] {400});
        pts.put("b23Pressure", new double[] {700});
        pts.put("b23Temperature", new double[] {30});
        pts.put("surfaceTension", new double[] {300});
        pts.put("viscosity", new double[] {997, 300});
        pts.put("thermalConductivityBackground", new double[] {997, 300});
        pts.put("thermalConductivity", new double[] {1, 500});
        pts.put("thermalConductivityRhoT", new double[] {400, 650});
        pts.put("dielectricConstant", new double[] {300, 997});
        pts.put("refractiveIndex", new double[] {300, 997, 0.589});
        pts.put("qualityPh", new double[] {1, hMid});
        pts.put("qualityPs", new double[] {1, sMid});

        // Scenario: every in-scope method has an overload.
        Set<String> inScope = new LinkedHashSet<>();
        for (String line : Check.text("docs/uncertainty-scope.md").split("\n")) {
            if (line.startsWith("| `") && line.contains("| in scope |")) {
                String full = line.substring(3, line.indexOf('`', 3));
                String fn = full.substring(full.indexOf("::") + 2);
                if (full.contains("::") && !fn.endsWith("_u") && !fn.endsWith("_propagate")
                        && !full.startsWith("rm_steam_")) {
                    inScope.add(camel(fn));
                }
            }
        }
        Check.require(inScope.size() >= 30, "scope rows read: " + inScope.size());
        for (String name : inScope) {
            Check.require(pts.containsKey(name), "no test point for " + name);
            Method plain = find(name, double.class, pts.get(name).length, false);
            Method over = find(name, Measured.class, pts.get(name).length, false);
            Check.require(plain != null && over != null, "overload missing: " + name);
        }
        Check.require(inScope.containsAll(pts.keySet()), "point without scope row");

        // Scenario: value equals plain, and stdDev is 0 for exact inputs.
        for (Map.Entry<String, double[]> e : pts.entrySet()) {
            double[] a = e.getValue();
            Object[] pa = new Object[a.length];
            Object[] ma = new Object[a.length];
            for (int i = 0; i < a.length; i++) {
                pa[i] = a[i];
                ma[i] = Measured.exact(a[i]);
            }
            Object plain = call(find(e.getKey(), double.class, a.length, false), pa);
            Object over = call(find(e.getKey(), Measured.class, a.length, false), ma);
            double[] want;
            UncertainResult[] got;
            if (plain instanceof State s) {
                want = new double[] {s.p(), s.t(), s.rho(), s.v(), s.u(), s.h(), s.s(), s.cp(), s.cv(), s.w()};
                UncertainState u = (UncertainState) over;
                got = new UncertainResult[] {u.p(), u.t(), u.rho(), u.v(), u.u(), u.h(), u.s(), u.cp(), u.cv(),
                    u.w()};
            } else if (plain instanceof double[] d) {
                want = d;
                got = (UncertainResult[]) over;
            } else {
                want = new double[] {(Double) plain};
                got = new UncertainResult[] {(UncertainResult) over};
            }
            Check.require(want.length == got.length, "length: " + e.getKey());
            for (int i = 0; i < want.length; i++) {
                Check.require(got[i].isAvailable() && same(got[i].value(), want[i]) && got[i].stdDev() == 0.0,
                        "value equals plain: " + e.getKey() + " output " + i);
            }
        }

        // Scenario: C error is named.
        SteamException err = caught(() -> Steam.region1(Measured.exact(-1.0), Measured.exact(300.0)));
        Check.require(err.kind() == ErrorKind.INVALID_INPUT && "p".equals(err.field()), "C error: " + err);
        SteamException err2 = caught(() -> Steam.saturationTemperature(Measured.exact(1000.0)));
        Check.require(err2.kind() == ErrorKind.OUT_OF_RANGE && err2.getMessage().contains("p"), "C error 2: " + err2);

        // Scenario: near limit gives a warning that names the input.
        UncertainState near = Steam.region1(new Measured(3.0, 0.0), new Measured(274.0, 1.0));
        Check.require(near.rho().isAvailable() && near.rho().warnings().contains("near_limit: t"),
                "near_limit: " + near.rho());
        UncertainResult nearOne = Steam.saturationPressure(new Measured(273.2, 0.5));
        Check.require(nearOne.warnings().contains("near_limit: t"), "near_limit one: " + nearOne);

        // Scenario: jump on one output of a method with several outputs.
        UncertainState seam = Steam.statePt(new Measured(1.0, 0.01), new Measured(ts, 0.01));
        Check.require(seam.p().isAvailable() && seam.t().isAvailable(), "seam p and t");
        Check.require(!seam.rho().isAvailable() && seam.rho().reason() != null && !seam.rho().reason().isEmpty(),
                "seam rho unavailable");
        SteamException need = caught(() -> seam.rho().value());
        Check.require(need.kind() == ErrorKind.NO_VALUE, "unavailable read");

        // Scenario: a single output that is a jump is an error.
        // The C library flags no jump on a one-output method, so the rule is proved on the core that every
        // overload uses: one unavailable output is a binding exception.
        SteamException one = caught(() -> {
            Propagate.requireOutput(UncertainResult.unavailable("jump at a seam", java.util.List.of()));
            return null;
        });
        Check.require(one.kind() == ErrorKind.NO_VALUE, "single jump: " + one);

        // Scenario: linked inputs.
        double[][] r = {{1.0, 0.6}, {0.6, 1.0}};
        Measured p = new Measured(3.0, 0.05);
        Measured t = new Measured(300.0, 2.0);
        UncertainState lk = Steam.region1(p, t, r);
        double[] g = lk.h().gradient();
        double want = Propagate.stdDev(g, new double[] {0.05, 2.0}, r);
        Check.require(Math.abs(lk.h().stdDev() - want) <= 1e-9 * Math.abs(want), "linked formula");
        Check.require(Math.abs(lk.h().stdDev() - Steam.region1(p, t).h().stdDev()) > 0.0, "matrix changes the result");
        UncertainState ls = Steam.statePt(new Measured(1.0, 0.01), new Measured(ts, 0.01), r);
        Check.require(ls.p().isAvailable() && !ls.rho().isAvailable(), "linked seam");
        double[] gs = ls.p().gradient();
        Check.require(Math.abs(ls.p().stdDev() - Propagate.stdDev(gs, new double[] {0.01, 0.01}, r))
                <= 1e-9 * ls.p().stdDev(), "linked seam formula");
        System.out.println("UncertainOverloadsTest ok");
    }
}
