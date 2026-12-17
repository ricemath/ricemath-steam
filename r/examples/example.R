library(ricemathsteam)

water <- state_pt(3.0, 300.0) # pressure in MPa, temperature in K
cat(sprintf("density: %.3f kg/m^3\n", water[["rho"]]))
cat(sprintf("enthalpy: %.3f kJ/kg\n", water[["h"]]))
cat(sprintf("region: %d\n", region_of(3.0, 300.0)))
cat(sprintf("boiling temperature at 1 MPa: %.3f K\n", saturation_temperature(1.0)))
