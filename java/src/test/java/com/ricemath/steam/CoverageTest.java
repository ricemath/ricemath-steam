package com.ricemath.steam;

import java.lang.reflect.Method;
import java.util.List;
import java.util.Map;

/** Every function of the C header has a Java method or a named reason in java/README.md. */
public final class CoverageTest {
    /** Functions with no Java method of the same name, and the reason. */
    private static final Map<String, String> NO_METHOD = Map.of(
            "rm_steam_error_kind", "the package turns a status into ErrorKind itself",
            "rm_steam_error_kind_name", "ErrorKind is an enum and has its own name",
            "rm_steam_steam_state", "It gives a record of several results; the single functions that it joins are in this language.",
            "rm_steam_steam_state_f32", "It gives a record of several results; the single functions that it joins are in this language.");

    private CoverageTest() {
    }

    private static String camel(String c) {
        String[] parts = c.substring("rm_steam_".length()).split("_");
        StringBuilder b = new StringBuilder(parts[0]);
        for (int i = 1; i < parts.length; i++) {
            b.append(Character.toUpperCase(parts[i].charAt(0))).append(parts[i].substring(1));
        }
        return b.toString();
    }

    /**
     * Runs the test.
     *
     * @param args not used
     * @throws Exception when a check fails
     */
    public static void main(String[] args) throws Exception {
        String readme = Check.text("java/README.md");
        List<String> functions = Check.headerFunctions();
        Check.require(functions.size() >= 57, "header functions found: " + functions.size());
        int covered = 0;
        for (String c : functions) {
            // The forms of this language come with its own task.
            String plain = c.replaceFirst("_(ratio|i64)$", "");
            if (!plain.equals(c) && functions.contains(plain)) {
                continue;
            }
            boolean f32 = c.endsWith("_f32");
            String base = f32 ? c.substring(0, c.length() - 4) : c;
            String name = camel(base);
            boolean found = false;
            for (Method m : Steam.class.getMethods()) {
                if (m.getName().equals(name) && java.lang.reflect.Modifier.isStatic(m.getModifiers())
                        && (m.getParameterCount() == 0 || name.startsWith("property")
                        || m.getParameterTypes()[0] == (f32 ? float.class : double.class))) {
                    found = true;
                }
            }
            if (found) {
                covered++;
                Check.require(readme.contains("`" + name), "README does not describe " + name);
            } else {
                String reason = NO_METHOD.get(c);
                Check.require(reason != null, "no Java method and no entry for " + c);
                Check.require(readme.contains(c), "README does not name " + c + " with a reason");
            }
        }
        java.io.ByteArrayOutputStream buffer = new java.io.ByteArrayOutputStream();
        java.io.PrintStream saved = System.out;
        System.setOut(new java.io.PrintStream(buffer, true));
        try {
            ReadmeExample.main(new String[0]);
        } finally {
            System.setOut(saved);
        }
        String printed = buffer.toString().replace("\r\n", "\n");
        Check.require(readme.contains("```text\n" + printed + "```"), "README output differs from the example: " + printed);
        Check.require(readme.contains("Steam.region1(-1.0, 300.0)") && readme.contains("INVALID_INPUT p"), "README error example");
        System.out.println("CoverageTest ok: " + covered + " functions with a method, "
                + (functions.size() - covered) + " listed");
    }
}
