function r = ricemath_steam_call(name, varargin)
    % RICEMATH_STEAM_CALL call one function of the MEX gateway by name.
    %   r = ricemath_steam_call(name, x1, ...) passes real arrays to ricemath_steam_mex.
    %   Inputs are broadcast and the input shape is kept; single input gives single output.
    %   A C status throws ricemath:steam:<kind name> with the error detail text.
    %   This is a plain function on the path (no private folder: Octave does not find private
    %   functions of a namespace folder).
    %
    % Copyright (c) 2026 Kevin J. Rice
    r = ricemath_steam_mex(name, varargin{:});
end
