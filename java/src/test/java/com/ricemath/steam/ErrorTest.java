package com.ricemath.steam;

import java.io.File;
import java.nio.file.Path;

/** Input that the C library rejects gives a SteamException, and the process goes on. */
public final class ErrorTest {
    private ErrorTest() {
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
        SteamException e = caught(() -> Steam.region1(-1.0, 300.0));
        Check.require(e.kind() == ErrorKind.INVALID_INPUT && e.field().equals("p") && e.argumentPosition() == 0
                && !e.reason().isEmpty(), "invalid input: " + e);
        e = caught(() -> Steam.region1(3.0, 1000.0));
        Check.require(e.kind() == ErrorKind.OUT_OF_RANGE && e.field().equals("t") && e.argumentPosition() == 1,
                "out of range: " + e);
        e = caught(() -> Steam.region1(3.0f, Float.NaN));
        Check.require(e.kind() == ErrorKind.INVALID_INPUT && e.field().equals("t"), "f32 nan: " + e);
        e = caught(() -> Steam.saturationPressure(1.0));
        Check.require(e.kind() == ErrorKind.OUT_OF_RANGE, "saturation: " + e);
        Check.require(Steam.region1(3.0, 300.0).rho() > 900.0, "the library still works after errors");
        Check.require(!Steam.version().isEmpty(), "version");

        String file = Steam.libraryFileName();
        String java = Path.of(System.getProperty("java.home"), "bin", "java").toString();
        Process p = new ProcessBuilder(java, "--enable-native-access=ALL-UNNAMED", "-cp",
                System.getProperty("java.class.path"), "-Dricemath.steam.lib=" + File.separator + "no" + File.separator
                + "such" + File.separator + file, "com.ricemath.steam.ReadmeExample")
                .redirectErrorStream(true).start();
        String output = new String(p.getInputStream().readAllBytes());
        Check.require(p.waitFor() != 0, "the loader accepted a missing file");
        Check.require(output.contains("ricemath.steam.lib") && output.contains(file), "loader message: " + output);
        System.out.println("ErrorTest ok");
    }
}
