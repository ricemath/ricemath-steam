package com.ricemath.steam;

/** The kind of an error that the C library reports. */
public enum ErrorKind {
    /** An input is NaN, infinite or not more than 0. */
    INVALID_INPUT,
    /** An input is outside its range. */
    OUT_OF_RANGE,
    /** The result is not a finite number, or no value exists. */
    NO_VALUE,
    /** A pointer that the call needs was null. */
    NULL_POINTER,
    /** The library stopped on an internal fault. */
    PANIC,
    /** A std_dev is negative, infinite or NaN. */
    INVALID_STD_DEV,
    /** The function has no uncertainty support. */
    UNCERTAIN_UNSUPPORTED,
    /** An error of a kind that this package does not know. */
    UNKNOWN_ERROR;

    static ErrorKind of(int kind) {
        if (kind == 7) {
            return INVALID_STD_DEV;
        }
        if (kind == 8) {
            return UNCERTAIN_UNSUPPORTED;
        }
        return kind >= 1 && kind <= 5 ? values()[kind - 1] : UNKNOWN_ERROR;
    }
}
