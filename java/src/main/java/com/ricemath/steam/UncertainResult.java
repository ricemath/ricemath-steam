package com.ricemath.steam;

import java.util.List;

/** One output of an uncertain call: value, std_dev, gradient and warnings. */
public final class UncertainResult {
    /** The value. */
    private final double value;
    /** The standard deviation. */
    private final double stdDev;
    /** The gradient by input. */
    private final double[] gradient;
    /** The warnings. */
    private final List<String> warnings;
    /** The reason when unavailable, else null. */
    private final String reason;

    private UncertainResult(double value, double stdDev, double[] gradient, List<String> warnings, String reason) {
        this.value = value;
        this.stdDev = stdDev;
        this.gradient = gradient.clone();
        this.warnings = List.copyOf(warnings);
        this.reason = reason;
    }

    /**
     * Makes an available result.
     *
     * @param value the value
     * @param stdDev the standard deviation
     * @param gradient the gradient by input
     * @param warnings the warnings
     * @return the result
     */
    public static UncertainResult available(double value, double stdDev, double[] gradient, List<String> warnings) {
        return new UncertainResult(value, stdDev, gradient, warnings, null);
    }

    /**
     * Makes an unavailable result.
     *
     * @param reason why the output is unavailable
     * @param warnings the warnings
     * @return the result
     */
    public static UncertainResult unavailable(String reason, List<String> warnings) {
        return new UncertainResult(Double.NaN, Double.NaN, new double[0], warnings, reason);
    }

    /**
     * Tells if the output is available.
     *
     * @return true when value and std_dev can be read
     */
    public boolean isAvailable() {
        return reason == null;
    }

    private void need() {
        if (reason != null) {
            throw new SteamException(ErrorKind.NO_VALUE, "", reason);
        }
    }

    /**
     * Returns the value.
     *
     * @return the value
     * @throws SteamException when the output is unavailable
     */
    public double value() {
        need();
        return value;
    }

    /**
     * Returns the standard deviation.
     *
     * @return the std_dev
     * @throws SteamException when the output is unavailable
     */
    public double stdDev() {
        need();
        return stdDev;
    }

    /**
     * Returns the gradient by input.
     *
     * @return a copy of the gradient
     * @throws SteamException when the output is unavailable
     */
    public double[] gradient() {
        need();
        return gradient.clone();
    }

    /**
     * Returns the warnings.
     *
     * @return the warnings, not changeable
     */
    public List<String> warnings() {
        return warnings;
    }

    /**
     * Returns the reason of an unavailable output.
     *
     * @return the reason, or null when available
     */
    public String reason() {
        return reason;
    }

    @Override
    public String toString() {
        String head = reason == null ? "UncertainResult[value=" + value + ", stdDev=" + stdDev
                : "UncertainResult[unavailable: " + reason;
        return head + ", warnings=" + warnings + "]";
    }
}
