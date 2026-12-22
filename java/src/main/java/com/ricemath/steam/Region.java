package com.ricemath.steam;

/** A region of the IAPWS-IF97 formulation. */
public enum Region {
    /** Region 1: liquid water. */
    LIQUID,
    /** Region 2: steam. */
    STEAM,
    /** Region 3: dense fluid near the critical point. */
    DENSE_FLUID,
    /** Region 5: high-temperature steam. */
    HIGH_TEMPERATURE_STEAM;

    static Region of(int code) {
        return switch (code) {
            case 1 -> LIQUID;
            case 2 -> STEAM;
            case 3 -> DENSE_FLUID;
            case 5 -> HIGH_TEMPERATURE_STEAM;
            default -> throw new IllegalStateException("unknown region code " + code);
        };
    }
}
