/* Bulk header of ricemath-steam. Hand written; the plain header is unchanged.
 * One call for a whole column of rows, and the function that finds an id from a name.
 * Each row uses the plain function of the same name; the sources of that function are the
 * sources of the row (see its `# References` in the Rust docs).
 * rm_steam_function_id(name): the id (0 or more) of the function, -4 for an unknown name,
 *   -2 for a null name.
 * rm_steam_function_count(): the number of functions; the ids are 0 to count - 1.
 * rm_steam_function_shape: writes the number of inputs and results; 0, or -1 unknown function.
 * rm_steam_call_batch: inputs holds one pointer for each input of the function, input_lens the
 *   length of each (rows, or 1 to use one value for every row); outputs holds one pointer for each
 *   result, each with room for rows doubles; row_status has room for rows codes (0 good, 1
 *   invalid_input, 2 out_of_range, 3 no_value). A bad row has NaN results and a non-zero status.
 *   Return 0 on success, -1 unknown function, -2 null pointer, -3 length not rows and not 1.
 *   An error of the call is found before a value is written. Input and result names of each
 *   function: the table ricemath_steam::bulk::FUNCTIONS. A function with a state result writes
 *   the fields in the order p, t, rho, v, u, h, s, cp, cv, w.
 * rm_steam_call_batch_stats: as rm_steam_call_batch, with a last argument, a pointer to a
 *   rm_steam_bulk_stats. NULL means none: the call is then the call of rm_steam_call_batch, with
 *   the same bits. The first field of the structure is its own size (set it to sizeof); a smaller
 *   size gives -5. outputs may be NULL and one outputs[k] may be NULL: that result is not stored
 *   (only the statistics are wanted). The call fills the structure with the statistics of its own
 *   rows of result column `column`: summary, counts of rows below each limit (and at or above),
 *   histogram counts, and one summary for each group (group_ids is indexed by first_row + row).
 *   A bad row is counted as failed. Limits: at most 16; groups: at most 64.
 *   Welford (1962) update, Chan, Golub and LeVeque (1983) merge; no page or equation is cited.
 * rm_steam_summary_merge, rm_steam_stats_merge: add the second structure to the first; the
 *   shapes (limits, histogram edges and bins, groups) must be equal, else -5.
 */
#ifndef RICEMATH_STEAM_BULK_H
#define RICEMATH_STEAM_BULK_H
#include <stddef.h>
#include <stdint.h>
typedef struct rm_steam_summary {
    size_t size;
    uint64_t count, failed;
    double mean, variance, std_dev; /* NaN when not defined */
    int32_t has_min, has_max;
    uint64_t min_row;
    double min;
    uint64_t max_row;
    double max;
    uint64_t state[12]; /* private */
} rm_steam_summary;
typedef struct rm_steam_bulk_stats {
    size_t size; /* sizeof(rm_steam_bulk_stats), first field */
    size_t column;
    uint64_t first_row;
    rm_steam_summary summary;
    size_t n_limits;
    const double *limits;
    uint64_t *below, *at_or_above;
    size_t bins;
    double low, high;
    uint64_t *bin_counts;
    uint64_t hist_below, hist_above;
    size_t n_groups;
    const uint32_t *group_ids;
    size_t n_group_ids;
    rm_steam_summary *groups;
} rm_steam_bulk_stats;
#ifdef __cplusplus
extern "C" {
#endif
int32_t rm_steam_function_id(const char *name);
int32_t rm_steam_function_count(void);
int32_t rm_steam_function_shape(int32_t function, size_t *n_inputs, size_t *n_outputs);
int32_t rm_steam_call_batch(int32_t function, size_t rows, const double *const *inputs, const size_t *input_lens, double *const *outputs, int32_t *row_status);
int32_t rm_steam_call_batch_stats(int32_t function, size_t rows, const double *const *inputs, const size_t *input_lens, double *const *outputs, int32_t *row_status, rm_steam_bulk_stats *stats);
int32_t rm_steam_summary_merge(rm_steam_summary *target, const rm_steam_summary *other);
int32_t rm_steam_stats_merge(rm_steam_bulk_stats *target, const rm_steam_bulk_stats *other);
#ifdef __cplusplus
}
#endif
#endif
