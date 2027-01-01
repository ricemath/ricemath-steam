function count = ricemath_steam_function_count()
    % RICEMATH_STEAM_FUNCTION_COUNT number of functions in the C bulk registry.
    %   count = ricemath_steam_function_count() gives the number of valid bulk function ids.
    %
    % Copyright (c) 2026 Kevin J. Rice
    count = ricemath_steam_mex('function_count');
end
