package com.ricemath.steam;

import java.nio.file.Files;

/** State pairs, the property-by-name call and the ionization constant against the files of tests/data. */
public final class PairsTest {
    private PairsTest() {
    }

    private static double rel(double got, double want) {
        return Math.abs(got - want) / Math.max(Math.abs(want), 1e-300);
    }

    private static void wetRows() throws Exception {
        int n = 0;
        for (String line : Files.readAllLines(Check.root().resolve("tests/data/state_pairs.tsv"))) {
            String[] c = line.split("\t");
            if (!c[0].equals("wet")) {
                continue;
            }
            double x = Double.parseDouble(c[1]);
            double p = Double.parseDouble(c[2]);
            double t = Double.parseDouble(c[3]);
            double h = Double.parseDouble(c[6]);
            Check.require(Math.abs(Steam.stateTx(t, x).h() - h) <= 1e-6 + 1e-7 * Math.abs(h), "tx " + line);
            Check.require(rel(Steam.statePx(p, x).t(), t) <= 1e-8, "px " + line);
            n++;
        }
        Check.require(n >= 80, "wet rows: " + n);
    }

    private static void ionizationRows() throws Exception {
        int n = 0;
        for (String line : Files.readAllLines(Check.root().resolve("tests/data/ionization_reference.tsv"))) {
            String[] c = line.split("\t");
            if (!c[0].equals("check") && !c[0].equals("grid")) {
                continue;
            }
            double want = Double.parseDouble(c[3]);
            double got = Steam.ionizationPkw(Double.parseDouble(c[1]), Double.parseDouble(c[2]) * 1000.0);
            if (c[0].equals("check")) {
                int digits = c[3].contains(".") ? c[3].split("\\.")[1].length() : 0;
                Check.require(Math.abs(got - want) <= 0.5 * Math.pow(10.0, -digits), "check " + line);
            } else {
                Check.require(Math.abs(got - want) <= 1e-12 * Math.abs(want), "grid " + line);
            }
            n++;
        }
        Check.require(n > 0, "ionization rows");
    }

    private static boolean fails(Runnable call, ErrorKind kind) {
        try {
            call.run();
            return false;
        } catch (SteamException e) {
            return kind == null || e.kind() == kind;
        }
    }

    /**
     * Runs the test.
     *
     * @param args not used
     * @throws Exception when a check fails
     */
    public static void main(String[] args) throws Exception {
        wetRows();
        ionizationRows();
        double rho = Steam.statePt(10.0, 700.0).rho();
        Check.require(Steam.property(5, 1, 10.0, 0, 700.0) == rho, "property by code");
        Check.require(Steam.propertyText("D", "P", 10.0, "T", 700.0) == rho, "property by text");
        Check.require(Math.abs(Steam.neutralPh(10.0, 400.0) - Steam.ionizationPkwPt(10.0, 400.0) / 2) < 1e-12, "neutral pH");
        Check.require(Math.abs(Steam.stateTx(400.0f, 0.5f).h() - Steam.stateTx(400.0, 0.5).h()) < 1e-3 * Steam.stateTx(400.0, 0.5).h(), "f32");
        Check.require(fails(() -> Steam.statePx(1.0, 1.5), ErrorKind.OUT_OF_RANGE), "invalid px");
        Check.require(fails(() -> Steam.propertyText("bad", "P", 10.0, "T", 700.0), ErrorKind.INVALID_INPUT), "invalid name");
        Check.require(fails(() -> Steam.ionizationPkwPt(0.0, 300.0), null), "invalid pkw");
        double s = Steam.region1(2.0, 275.0).s();
        double[] roots = Steam.pressuresTs(275.0, s);
        Check.require(roots.length == 2 && Math.abs(roots[0] - 2.0) < 1e-8 && roots[1] > 10.0, "two roots");
        System.out.println("PairsTest ok");
    }
}
