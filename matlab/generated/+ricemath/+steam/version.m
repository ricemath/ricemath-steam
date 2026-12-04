function v = version()
%VERSION version text of the C library (equals Cargo.toml).
%   v = ricemath.steam.version()
%
% Copyright (c) 2026 Kevin J. Rice
    v = ricemath_steam_call('version');
end
