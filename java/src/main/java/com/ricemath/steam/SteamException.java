package com.ricemath.steam;

/** The error of a call that the C library rejected. */
public final class SteamException extends RuntimeException {
    /** The serial version. */
    private static final long serialVersionUID = 1L;
    /** Detail flag: {@code expected} is set. */
    public static final int HAS_EXPECTED = 1;
    /** Detail flag: {@code found} is set. */
    public static final int HAS_FOUND = 2;
    /** Detail flag: {@code index} is set. */
    public static final int HAS_INDEX = 4;
    /** Detail flag: {@code expectedValue} is set. */
    public static final int HAS_EXPECTED_VALUE = 8;
    /** Detail flag: {@code foundValue} is set. */
    public static final int HAS_FOUND_VALUE = 16;

    /** The kind of the error detail. */
    private final ErrorKind kind;
    /** The position of the error detail. */
    private final int position;
    /** The set of the error detail. */
    private final int set;
    /** The expected of the error detail. */
    private final long expected;
    /** The found of the error detail. */
    private final long found;
    /** The index of the error detail. */
    private final long index;
    /** The expectedValue of the error detail. */
    private final double expectedValue;
    /** The foundValue of the error detail. */
    private final double foundValue;
    /** The field of the error detail. */
    private final String field;
    /** The reason of the error detail. */
    private final String reason;

    SteamException(ErrorKind kind, int position, int set, long[] counts, double[] values,
            String field, String reason) {
        super(kind + (field.isEmpty() ? "" : " " + field) + (reason.isEmpty() ? "" : ": " + reason));
        this.kind = kind;
        this.position = position;
        this.set = set;
        this.expected = counts[0];
        this.found = counts[1];
        this.index = counts[2];
        this.expectedValue = values[0];
        this.foundValue = values[1];
        this.field = field;
        this.reason = reason;
    }

    SteamException(ErrorKind kind, String field, String reason) {
        this(kind, -1, 0, new long[3], new double[2], field, reason);
    }

    /**
     * Returns the kind of the error.
     *
     * @return the kind
     */
    public ErrorKind kind() {
        return kind;
    }

    /**
     * Returns the zero-based position of the failing argument.
     *
     * @return the position, or -1 when the error names none
     */
    public int argumentPosition() {
        return position;
    }

    /**
     * Returns the mask of the detail fields that are set.
     *
     * @return a mask of the HAS_ flags
     */
    public int set() {
        return set;
    }

    /**
     * Returns the expected count.
     *
     * @return the count, valid when HAS_EXPECTED is set
     */
    public long expected() {
        return expected;
    }

    /**
     * Returns the found count.
     *
     * @return the count, valid when HAS_FOUND is set
     */
    public long found() {
        return found;
    }

    /**
     * Returns the index of the failing item.
     *
     * @return the index, valid when HAS_INDEX is set
     */
    public long index() {
        return index;
    }

    /**
     * Returns the expected value.
     *
     * @return the value, valid when HAS_EXPECTED_VALUE is set
     */
    public double expectedValue() {
        return expectedValue;
    }

    /**
     * Returns the found value.
     *
     * @return the value, valid when HAS_FOUND_VALUE is set
     */
    public double foundValue() {
        return foundValue;
    }

    /**
     * Returns the name of the failing argument.
     *
     * @return the name, or an empty string
     */
    public String field() {
        return field;
    }

    /**
     * Returns the rule that failed.
     *
     * @return the reason, or an empty string
     */
    public String reason() {
        return reason;
    }
}
