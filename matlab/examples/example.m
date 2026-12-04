% Typical water and steam calculations; pressure in MPa and temperature in K.
% Copyright (c) 2026 Kevin J. Rice
water = ricemath.steam.state_pt(3, 300);
fprintf('state_pt(3, 300): h %.12g kJ/kg\n', water.h);
pressure = ricemath.steam.saturation_pressure(373.15);
fprintf('saturation_pressure(373.15): %.12g MPa\n', pressure);
mu = ricemath.steam.viscosity(1000, 300);
fprintf('viscosity(1000, 300): %.12g Pa s\n', mu);
sigma = ricemath.steam.surface_tension(single(300));
fprintf('surface_tension(single(300)): %.12g N/m\n', sigma);
[unused, err] = ricemath.steam.region1(-1, 300);
fprintf('region1(-1, 300): status %.12g kind %s field %s\n', ...
        err.status, err.kind_name, err.field);
