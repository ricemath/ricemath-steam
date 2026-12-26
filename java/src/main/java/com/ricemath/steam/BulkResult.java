package com.ricemath.steam;

/**
 * The columns of one bulk call. A state function gives the results p, t, rho, v, u, h, s, cp, cv, w.
 *
 * @param outputs one column for each result of the function
 * @param status one code for each row: 0 good, 1 invalid_input, 2 out_of_range, 3 no_value; a bad row
 *     has NaN results
 */
public record BulkResult(double[][] outputs, int[] status) {
}
