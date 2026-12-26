function [outs, status] = ricemath_steam_bulk(name, varargin)
    % RICEMATH_STEAM_BULK one call of the C library for a whole column.
    %   [outs, status] = ricemath_steam_bulk(name, x1, ...) takes one real array for each input
    %   (rows, or one value used in every row). outs is a cell with one column vector for each
    %   result; status is an int32 column (0 good, 1 invalid_input, 2 out_of_range, 3 no_value).
    %   A failed row has NaN results and a status that is not 0. Input columns of other lengths
    %   throw ricemath:steam:invalid_input and write nothing.
    %
    % Copyright (c) 2026 Kevin J. Rice
    cols = cellfun(@(x) double(x(:)), varargin, 'UniformOutput', false);
    [outs, status] = ricemath_steam_mex('bulk', name, cols{:});
end
