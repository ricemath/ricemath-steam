package com.ricemath.steam;

import java.nio.file.Files;

/** Replays tests/data/ for the conductivity with the critical enhancement and the metastable vapour. */
public final class AdditionsTest {
    private AdditionsTest() {
    }

    private static double field(State s, String name) {
        return switch (name) {
            case "v" -> s.v();
            case "u" -> s.u();
            case "h" -> s.h();
            case "s" -> s.s();
            case "cp" -> s.cp();
            case "cv" -> s.cv();
            case "w" -> s.w();
            case "rho" -> s.rho();
            default -> throw new AssertionError("field " + name);
        };
    }

    private static void rejects(Runnable call, String what) {
        try {
            call.run();
        } catch (SteamException e) {
            return;
        }
        throw new AssertionError(what + " accepted an invalid input");
    }

    /** Runs the checks. */
    public static void main(String[] args) throws Exception {
        int rows = 0;
        for (String line : Files.readAllLines(Check.root().resolve("tests/data/conductivity_critical.tsv"))) {
            if (line.startsWith("#") || line.startsWith("function\t")) {
                continue;
            }
            String[] r = line.split("\t", -1);
            double a = Double.parseDouble(r[1]);
            double b = Double.parseDouble(r[2]);
            if (!r[3].equals("-")) {
                final double x = a;
                final double y = b;
                final boolean p = r[0].equals("thermal_conductivity");
                rejects(() -> {
                    double ignored = p ? Steam.thermalConductivity(x, y) : Steam.thermalConductivityRhoT(x, y);
                    Check.require(Double.isNaN(ignored), "unreachable");
                }, line);
                rows++;
                continue;
            }
            double o = Double.parseDouble(r[4]);
            double rel = Double.parseDouble(r[5]);
            double got = r[0].equals("thermal_conductivity") ? Steam.thermalConductivity(a, b)
                : Steam.thermalConductivityRhoT(a, b);
            Check.require(Math.abs(got - o) <= rel * Math.abs(o), line);
            rows++;
        }
        double eps = Math.scalb(1.0, -52);
        for (String line : Files.readAllLines(Check.root().resolve("tests/data/region2_metastable.tsv"))) {
            if (line.startsWith("#") || line.startsWith("function\t")) {
                continue;
            }
            String[] r = line.split("\t", -1);
            State s = Steam.region2Metastable(Double.parseDouble(r[1]), Double.parseDouble(r[2]));
            double o = Double.parseDouble(r[4]);
            double bound = Double.parseDouble(r[6]) * eps * Double.parseDouble(r[5]);
            Check.require(Math.abs(field(s, r[0].substring(r[0].indexOf('.') + 1)) - o) <= bound, line);
            rows++;
        }
        Check.require(rows > 50, "rows replayed: " + rows);
        rejects(() -> Steam.thermalConductivity(-1.0, 300.0), "thermalConductivity");
        rejects(() -> Steam.thermalConductivityRhoT(-1.0, 300.0), "thermalConductivityRhoT");
        rejects(() -> Steam.region2Metastable(-1.0, 300.0), "region2Metastable");
        rejects(() -> Steam.dielectricConstant(-1.0, 300.0), "dielectricConstant");
        rejects(() -> Steam.refractiveIndex(300.0, 997.0, -1.0), "refractiveIndex");
        double eps78 = Steam.dielectricConstant(298.15, 997.0);
        Check.require(eps78 > 77.0 && eps78 < 80.0, "dielectric constant of water near 25 C: " + eps78);
        double n = Steam.refractiveIndex(298.15, 997.0, 0.589);
        Check.require(n > 1.32 && n < 1.34, "refractive index of water near 25 C: " + n);
        Check.require(Steam.dielectricConstant(300.0f, 997.0f) > 70.0f, "f32 dielectric");
        Check.require(Steam.refractiveIndex(300.0f, 997.0f, 0.589f) > 1.3f, "f32 refractive");
        Check.require(Steam.thermalConductivity(1.0f, 300.0f) > 0.5f, "f32 conductivity");
        Check.require(Steam.thermalConductivityRhoT(500.0f, 650.0f) > 0.05f, "f32 conductivity rho");
        Check.require(Steam.region2Metastable(1.0f, 450.0f).rho() > 0.0f, "f32 metastable");
        String readme = Check.text("java/README.md");
        for (double value : new double[] {
                Steam.thermalConductivity(20.0, 620.0),
                Steam.thermalConductivityRhoT(222.0, 647.35),
                Steam.region2Metastable(1.0, 450.0).h(),
                Steam.dielectricConstant(300.0, 997.0),
                Steam.refractiveIndex(273.15, 999.84, 0.589) }) {
            String output = String.format(java.util.Locale.ROOT, "%.15g", value);
            Check.require(readme.contains("```text\n" + output + "\n```"), "addition example output " + output);
        }
        System.out.println("AdditionsTest: " + rows + " rows ok");
    }
}
