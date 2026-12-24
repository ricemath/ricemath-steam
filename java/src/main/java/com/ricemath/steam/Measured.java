package com.ricemath.steam;

/**
 * A value with its standard deviation.
 *
 * @param value the value
 * @param stdDev the standard deviation, finite and not negative
 */
public record Measured(double value, double stdDev) {
    /** Checks the standard deviation. */
    public Measured {
        if (!(stdDev >= 0.0) || Double.isInfinite(stdDev)) {
            throw new SteamException(ErrorKind.INVALID_STD_DEV, "std_dev",
                    "std_dev must be finite and not negative");
        }
    }

    /**
     * Returns an exact value, with std_dev 0.
     *
     * @param x the value
     * @return the value with std_dev 0
     */
    public static Measured exact(double x) {
        return new Measured(x, 0.0);
    }
}
