package com.ricemath.steam;

/** The complete example of java/README.md. */
public final class ReadmeExample {
    private ReadmeExample() {
    }

    /**
     * Prints the state of water at 3 MPa and 300 K, then an error.
     *
     * @param args not used
     */
    public static void main(String[] args) {
        State s = Steam.region1(3.0, 300.0);
        System.out.printf(java.util.Locale.ROOT, "rho = %.6f kg/m3, h = %.6f kJ/kg%n", s.rho(), s.h());
        try {
            Steam.region1(-1.0, 300.0);
        } catch (SteamException e) {
            System.out.println(e.kind() + " " + e.field() + ": " + e.reason());
        }
    }
}
