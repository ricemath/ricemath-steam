package com.ricemath.steam;

/**
 * The result of {@link Steam#bulkStats}: the columns of {@link BulkResult} and the statistics.
 *
 * @param outputs one column for each result of the function; empty when the values were left out
 * @param status one code for each row: 0 good, 1 invalid_input, 2 out_of_range, 3 no_value
 * @param statistics the statistics calculated by the library
 */
public record BulkStatsResult(double[][] outputs, int[] status, BulkStatistics statistics) {
}
