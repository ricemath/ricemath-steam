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
 */
#ifndef RICEMATH_STEAM_BULK_H
#define RICEMATH_STEAM_BULK_H
#include <stddef.h>
#include <stdint.h>
#ifdef __cplusplus
extern "C" {
#endif
int32_t rm_steam_function_id(const char *name);
int32_t rm_steam_function_count(void);
int32_t rm_steam_function_shape(int32_t function, size_t *n_inputs, size_t *n_outputs);
int32_t rm_steam_call_batch(int32_t function, size_t rows, const double *const *inputs, const size_t *input_lens, double *const *outputs, int32_t *row_status);
#ifdef __cplusplus
}
#endif
#endif
