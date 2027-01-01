package com.ricemath.steam;

/** Bulk call: one call for a whole column; the rows agree with the plain call. */
public final class BulkTest {
    private BulkTest() {
    }

    private static boolean same(double a, double b) {
        return Double.doubleToLongBits(a) == Double.doubleToLongBits(b);
    }

    private static void refuses(Runnable call, String what) {
        try {
            call.run();
        } catch (IllegalArgumentException e) {
            return;
        }
        throw new AssertionError(what + " was accepted");
    }

    /** Scenario: good rows agree and the bad row is marked (bad row first and last). */
    static void goodRowsAgreeAndBadRowIsMarked() {
        double[] temps = {-1, 300, 400, 450, 500, 700};
        BulkResult r = Steam.bulk("saturation_pressure", temps);
        for (int i = 0; i < temps.length; i++) {
            double plain = Double.NaN;
            boolean bad = false;
            try {
                plain = Steam.saturationPressure(temps[i]);
            } catch (SteamException e) {
                bad = true;
            }
            if (bad) {
                Check.require(r.status()[i] != 0 && Double.isNaN(r.outputs()[0][i]), "bad row " + i + " not marked");
            } else {
                Check.require(r.status()[i] == 0 && same(r.outputs()[0][i], plain), "row " + i + " differs");
            }
        }
        Check.require(r.status()[0] == 1 && r.status()[5] == 2, "codes first 1, last 2");
    }

    /** Scenario: one library call for 1000 rows. */
    static void oneCallForThousandRows() {
        double[] temps = new double[1000];
        for (int i = 0; i < temps.length; i++) {
            temps[i] = 280 + 0.3 * i;
        }
        long before = Steam.bulkCalls();
        BulkResult r = Steam.bulk("saturation_pressure", temps);
        Check.require(Steam.bulkCalls() - before == 1, "one call into the C library");
        Check.require(r.status().length == 1000 && same(r.outputs()[0][777], Steam.saturationPressure(temps[777])),
                "row 777 differs");
    }

    /** Scenario: a constant input applies to each row. */
    static void constantInput() {
        double[] rho = {900, 950, 1000};
        BulkResult r = Steam.bulk("viscosity", rho, new double[] {400});
        for (int i = 0; i < rho.length; i++) {
            Check.require(same(r.outputs()[0][i], Steam.viscosity(rho[i], 400.0)), "constant second, row " + i);
        }
        BulkResult s = Steam.bulk("viscosity", new double[] {1000}, new double[] {400, 500});
        Check.require(same(s.outputs()[0][1], Steam.viscosity(1000.0, 500.0)), "constant first input");
    }

    /** Scenario: edge lengths follow the C rule. */
    static void edgeLengths() {
        BulkResult e = Steam.bulk("saturation_pressure", new double[0]);
        Check.require(e.status().length == 0 && e.outputs()[0].length == 0, "empty column");
        BulkResult one = Steam.bulk("saturation_pressure", new double[] {300});
        Check.require(one.status().length == 1 && same(one.outputs()[0][0], Steam.saturationPressure(300.0)), "one row");
        BulkResult st = Steam.bulk("saturated_liquid", new double[] {300, 400});
        Check.require(st.outputs().length == 10 && same(st.outputs()[1][1], Steam.saturatedLiquid(400.0).t()),
                "state columns");
        refuses(() -> Steam.bulk("viscosity", new double[] {900, 950, 1000}, new double[] {400, 500}), "lengths 3 and 2");
        refuses(() -> Steam.bulk("viscosity", new double[0], new double[] {400, 500}), "lengths 0 and 2");
        refuses(() -> Steam.bulk("no_such_function", new double[] {1}), "an unknown name");
        refuses(() -> Steam.bulk("viscosity", new double[] {1}), "a wrong number of columns");
    }

    /** Runs the checks. */
    public static void main(String[] args) throws Exception {
        // Given the registry, when counted through C, then all registered ids are included.
        long expectedCount = Check.text("src/bulk.rs").lines().filter(line -> line.startsWith("        id: ")).count();
        Check.require(Steam.functionCount() == expectedCount, "bulk function count");
        goodRowsAgreeAndBadRowIsMarked();
        oneCallForThousandRows();
        constantInput();
        edgeLengths();
        System.out.println("java bulk ok");
    }
}
