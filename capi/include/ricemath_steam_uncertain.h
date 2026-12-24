/* Optional uncertainty header of ricemath-steam. Hand written; the plain header is unchanged. */
#ifndef RICEMATH_STEAM_UNCERTAIN_H
#define RICEMATH_STEAM_UNCERTAIN_H
#include <stdint.h>
#include "ricemath_steam.h"
#ifdef __cplusplus
extern "C" {
#endif
/* Frozen layout, equal in each ricemath library. Each type has its own guard, so a
 * header of another library may define the same type first, in either order.
 * rm_measured: value at offset 0, std_dev at offset 8, size 16.
 * rm_measured_out: value 0, std_dev 8, note 16, size 24.
 * rm_measured_f32: value 0, std_dev 4, size 8.
 * rm_measured_out_f32: value 0, std_dev 4, note 8, size 12.
 * Note: 0 is nothing to report; else kind + 256 * (input position + 1), position zero-based.
 * Kind 1 near_limit; kind 2 unavailable (value and std_dev are NaN).
 * Kind alone is a seam with no named input. A call with a note returns status 0.
 * rm_steam_note_text returns a static text for a note; never free it.
 */
#ifndef RM_MEASURED_DEFINED
#define RM_MEASURED_DEFINED
typedef struct { double value, std_dev; } rm_measured;
#endif
#ifndef RM_MEASURED_OUT_DEFINED
#define RM_MEASURED_OUT_DEFINED
typedef struct { double value, std_dev; int32_t note; } rm_measured_out;
#endif
#ifndef RM_MEASURED_F32_DEFINED
#define RM_MEASURED_F32_DEFINED
typedef struct { float value, std_dev; } rm_measured_f32;
#endif
#ifndef RM_MEASURED_OUT_F32_DEFINED
#define RM_MEASURED_OUT_F32_DEFINED
typedef struct { float value, std_dev; int32_t note; } rm_measured_out_f32;
#endif
/* Uncertainty status kinds (the numbers 1 to 6 of the plain header are unchanged). */
#define RM_STEAM_INVALID_STD_DEV 7
#define RM_STEAM_UNCERTAIN_UNSUPPORTED 8
#define RM_STEAM_NOTE_NEAR_LIMIT 1
#define RM_STEAM_NOTE_UNAVAILABLE 2
const char *rm_steam_note_text(int32_t note);
#ifdef __cplusplus
}
#endif
#endif
