function [r, err] = ricemath_steam_call(name, varargin)
    % RICEMATH_STEAM_CALL call one function of the MEX gateway by name.
    %   r = ricemath_steam_call(name, x1, ...) passes real arrays to ricemath_steam_mex.
    %   Inputs are broadcast and the input shape is kept; single input gives single output.
    %   [r, err] returns [] and the C error detail on failure, or err = [] on success.
    %   A one-output C status throws ricemath:steam:<kind name> with the error detail text.
    %   This is a plain function on the path (no private folder: Octave does not find private
    %   functions of a namespace folder).
    %
    % Copyright (c) 2026 Kevin J. Rice
    if strcmp(name, 'version') || strcmp(name, 'functions')
        r = ricemath_steam_mex(name, varargin{:});
        err = [];
        return
    end
    [r, err] = ricemath_steam_mex(name, varargin{:});
    if isempty(err)
        return
    end
    switch err.kind_name
        case 'invalid_input'
            message = ['invalid input ', err.field, ': ', err.reason];
        case 'out_of_range'
            message = ['out of range ', err.field, ': ', err.reason];
        case 'no_value'
            message = ['no value: ', err.reason];
        otherwise
            message = [strrep(err.kind_name, '_', ' '), ': ', err.reason];
    end
    err.message = message;
    if nargout < 2
        error(['ricemath:steam:', err.kind_name], '%s', message);
    end
end
