package com.ricemath.steam;

import java.util.List;

/** Checks the platform names and the error text of the loader. */
public final class LoaderTest {
    private LoaderTest() {
    }

    private static void eq(String want, String got) {
        if (!want.equals(got)) {
            throw new AssertionError("want " + want + " got " + got);
        }
    }

    /**
     * Runs the checks.
     *
     * @param args not used
     */
    public static void main(String[] args) {
        eq("linux-x86_64", Steam.platformKey("Linux", "amd64"));
        eq("linux-aarch64", Steam.platformKey("Linux", "aarch64"));
        eq("macos-aarch64", Steam.platformKey("Mac OS X", "aarch64"));
        eq("macos-x86_64", Steam.platformKey("Mac OS X", "x86_64"));
        eq("windows-x86_64", Steam.platformKey("Windows 11", "amd64"));
        String m = Steam.missingMessage("freebsd-riscv64", "libricemath_steam_capi.so", List.of());
        if (!m.contains("freebsd-riscv64") || !m.contains("ricemath.steam.lib")) {
            throw new AssertionError(m);
        }
        System.out.println("LoaderTest ok");
    }
}
