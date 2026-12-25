Plan: list C _u/_propagate funcs vs go/, implement first half in Go. Start Fri Dec 25 06:02:54 UTC 2026
Missing list (19, sorted): quality_ph quality_ps region2_metastable region3 region3_pt region5_ph region5_ps region5_thermal_coefficients saturated_liquid saturated_liquid_region3 saturated_vapor saturated_vapor_region3 state_ph state_ps state_pt thermal_coefficients_pt thermal_conductivity thermal_conductivity_rho_t wet_properties_px. Mine: first 10. Next: read go/state_u.go, implement simplest first, commit often.
region5 ph/ps/coeffs done+ref test pass; next region3, region3_pt, sat_*_region3, metastable, sat_liquid, quality
done: region3, region3_pt, sat_liquid_region3, metastable. next: saturated_liquid, quality_ph/ps, then tests+changelog
