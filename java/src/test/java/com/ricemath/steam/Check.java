package com.ricemath.steam;

import java.nio.file.Files;
import java.nio.file.Path;
import java.util.ArrayList;
import java.util.List;

/** Small helpers for the plain test programs. */
final class Check {
    private Check() {
    }

    static void require(boolean ok, String message) {
        if (!ok) {
            throw new AssertionError(message);
        }
    }

    static Path root() {
        return Path.of(System.getProperty("ricemath.steam.root", "."));
    }

    static String text(String relative) throws java.io.IOException {
        return Files.readString(root().resolve(relative));
    }

    static List<String> headerFunctions() throws java.io.IOException {
        List<String> names = new ArrayList<>();
        var m = java.util.regex.Pattern.compile("(rm_steam_\\w+)\\(").matcher(text("capi/include/ricemath_steam.h"));
        while (m.find()) {
            names.add(m.group(1));
        }
        return names;
    }
}
