function varargout = property_text(output, input1, value1, input2, value2)
%PROPERTY_TEXT the property by name (C export rm_steam_property_text).
%   r = ricemath.steam.property_text('D', 'P', 10, 'T', 700)
%
%   output, input1, input2  property names as text, case free (for example D, P, T)
%     value1, value2  the values, in the SI units of the crate
%
%   Errors: ricemath:steam:<kind> with kind one of invalid_input, out_of_range, no_value, null_pointer, panic, unknown_error.
%
% Copyright (c) 2026 Kevin J. Rice
    names = {
        'temperature t'
        'pressure p'
        'enthalpy h'
        'entropy s'
        'volume'
        'density d'
        'internal_energy internalenergy u'
        'cp c'
        'cv o'
        'speed_of_sound speedofsound a'
        'quality q'
        'viscosity v'
        'thermal_conductivity conductivity l'
        'surface_tension surfacetension i'
        'prandtl prandtl_number'
    };
    codes = zeros(1, 3);
    given = {output, input1, input2};
    labels = {'output', 'input1', 'input2'};
    for k = 1:3
        codes(k) = -1;
        word = lower(strtrim(char(given{k})));
        for j = 1:numel(names)
            if any(strcmp(word, strsplit(names{j}, ' ')))
                codes(k) = j - 1;
            end
        end
        if codes(k) < 0
            error('ricemath:steam:invalid_input', ...
                'invalid_input, argument %s: unknown property name', labels{k});
        end
    end
    [varargout{1:nargout}] = ricemath_steam_call('property', codes(1), codes(2), ...
        value1, codes(3), value2);
end
