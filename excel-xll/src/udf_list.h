UDF(b23_pressure, B23_PRESSURE, U1, "Pressure on the boundary between regions 2 and 3. t: K; result: MPa.")
UDF(b23_temperature, B23_TEMPERATURE, U1, "Temperature on the boundary between regions 2 and 3. p: MPa; result: K.")
UDF(thermal_conductivity_background, THERMAL_CONDUCTIVITY_BACKGROUND, U2, "Thermal conductivity without the critical enhancement. rho: kg/m^3; t: K; result: W/(m K).")
UDF(region1, REGION1, S2, "Liquid water state in region 1; the saturation side is not checked. p: MPa; t: K; row: p,t,rho,v,u,h,s,cp,cv,w (MPa,K,kg/m^3,m^3/kg,kJ/kg,kJ/(kg K),m/s).")
