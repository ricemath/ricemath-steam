package com.ricemath.steam;

import java.lang.reflect.InvocationTargetException;
import java.lang.reflect.Method;
import java.nio.file.Files;
import java.util.ArrayList;
import java.util.HashMap;
import java.util.List;
import java.util.Map;

/** Replays tests/fixtures/values.tsv and values_f32.tsv: route O, route T and route P. */
public final class ReplayTest {
    private ReplayTest() {
    }

    private static double num(String s) {
        return switch (s) {
            case "nan" -> Double.NaN;
            case "inf" -> Double.POSITIVE_INFINITY;
            case "-inf" -> Double.NEGATIVE_INFINITY;
            default -> Double.parseDouble(s);
        };
    }

    private static String camel(String s) {
        String[] parts = s.split("_");
        StringBuilder b = new StringBuilder(parts[0]);
        for (int i = 1; i < parts.length; i++) {
            b.append(Character.toUpperCase(parts[i].charAt(0))).append(parts[i].substring(1));
        }
        return b.toString();
    }

    private static Method find(String name, int argc, Class<?> type) throws NoSuchMethodException {
        Class<?>[] types = new Class<?>[argc];
        java.util.Arrays.fill(types, type);
        return Steam.class.getMethod(name, types);
    }

    private static int replay(String file, boolean f32) throws Exception {
        List<String> failures = new ArrayList<>();
        Map<String, double[]> last = new HashMap<>();
        double eps = f32 ? Math.scalb(1.0, -23) : Math.scalb(1.0, -52);
        int rows = 0;
        int errors = 0;
        for (String line : Files.readAllLines(Check.root().resolve("tests/fixtures/" + file))) {
            if (line.startsWith("#") || line.startsWith("function\t")) {
                continue;
            }
            String[] r = line.split("\t", -1);
            String[] key = r[0].split("\\.", 2);
            Object[] args = new Object[r[2].equals("-") ? 1 : 2];
            for (int i = 0; i < args.length; i++) {
                double v = num(r[1 + i]);
                args[i] = f32 ? (Object) (float) v : (Object) v;
            }
            Method method = find(camel(key[0]), args.length, f32 ? float.class : double.class);
            String at = file + " " + r[0] + java.util.Arrays.toString(args);
            rows++;
            Object got = null;
            SteamException error = null;
            try {
                got = method.invoke(null, args);
            } catch (InvocationTargetException e) {
                if (e.getCause() instanceof SteamException se) {
                    error = se;
                } else {
                    throw e;
                }
            }
            if (!r[3].equals("-")) {
                errors++;
                String[] want = r[3].split(":", 2);
                ErrorKind kind = switch (want[0]) {
                    case "InvalidInput" -> ErrorKind.INVALID_INPUT;
                    case "OutOfRange" -> ErrorKind.OUT_OF_RANGE;
                    default -> ErrorKind.NO_VALUE;
                };
                if (error == null || error.kind() != kind || (want.length > 1 && !want[1].equals(error.field()))) {
                    failures.add(at + ": expected " + r[3] + ", got " + (error == null ? "no error" : error));
                }
                continue;
            }
            if (error != null) {
                failures.add(at + ": unexpected " + error);
                continue;
            }
            double y;
            if (got instanceof Region region) {
                y = switch (region) {
                    case LIQUID -> 1;
                    case STEAM -> 2;
                    case DENSE_FLUID -> 3;
                    case HIGH_TEMPERATURE_STEAM -> 5;
                };
            } else if (key.length > 1) {
                y = ((Number) got.getClass().getMethod(key[1]).invoke(got)).doubleValue();
            } else {
                y = ((Number) got).doubleValue();
            }
            double o = num(r[4]);
            double bound = num(r[6]) * eps * num(r[5]);
            if (!(Math.abs(y - o) <= bound)) {
                failures.add(at + ": route O: got " + y + " oracle " + o + " bound " + bound);
            }
            if (!r[7].equals("-") && !r[8].equals("-") && !(Math.abs(y - num(r[7])) <= bound + num(r[8]))) {
                failures.add(at + ": route T");
            }
            if (!r[9].equals("-")) {
                double[] prev = last.put(r[10], new double[] {y, bound});
                double step = r[9].equals("up") ? y - (prev == null ? y : prev[0]) : (prev == null ? y : prev[0]) - y;
                if (prev != null && -step > 2 * Math.max(bound, prev[1])) {
                    failures.add(at + ": route P");
                }
            }
        }
        Check.require(rows > 5000 && errors > 100, "too few rows: " + rows + " " + errors);
        Check.require(failures.isEmpty(), failures.size() + " failed rows in " + file + ":\n"
                + String.join("\n", failures.subList(0, Math.min(failures.size(), 20))));
        return rows;
    }

    /**
     * Runs the test.
     *
     * @param args not used
     * @throws Exception when a check fails
     */
    public static void main(String[] args) throws Exception {
        int a = replay("values.tsv", false);
        int b = replay("values_f32.tsv", true);
        System.out.println("ReplayTest ok: " + a + " f64 rows, " + b + " f32 rows");
    }
}
