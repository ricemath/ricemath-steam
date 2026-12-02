#include "ricemath_steam.h"
#include <stdio.h>
int main(void)
{
    rm_steam_state s = {0};
    rm_steam_state_f32 f = {0};
    rm_steam_error_detail d = {0};
    double x = 0;
    int32_t region = 0;
    int32_t code = rm_steam_state_pt(3, 300, &s, NULL);
    printf("state_pt(3, 300): code %d rho %.15g h %.15g s %.15g w %.15g\n", (int)code, s.rho, s.h, s.s, s.w);
    code = rm_steam_region_of(3, 300, &region, NULL);
    printf("region_of(3, 300): code %d region %d\n", (int)code, (int)region);
    code = rm_steam_saturation_pressure(373.15, &x, NULL);
    printf("saturation_pressure(373.15): code %d %.15g MPa\n", (int)code, x);
    code = rm_steam_saturated_vapor(373.15, &s, NULL);
    printf("saturated_vapor(373.15): code %d h %.15g kJ/kg\n", (int)code, s.h);
    code = rm_steam_viscosity(1000, 300, &x, NULL);
    printf("viscosity(1000, 300): code %d %.15g Pa s\n", (int)code, x);
    code = rm_steam_region1_f32(3, 300, &f, NULL);
    printf("region1_f32(3, 300): code %d h %.6g kJ/kg\n", (int)code, (double)f.h);
    code = rm_steam_state_pt(50, 700, &s, &d);
    printf("state_pt(50, 700): code %d kind %s argument %d field %s\n", (int)code,
           rm_steam_error_kind_name(code), (int)(code / 256 - 1), d.field);
    return 0;
}
