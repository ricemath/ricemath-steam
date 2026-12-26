function [outs, status, stats] = ricemath_steam_bulk(name, varargin)
    % RICEMATH_STEAM_BULK one call of the C library for a whole column.
    %   [outs, status] = ricemath_steam_bulk(name, x1, ...) takes one real array for each input
    %   (rows, or one value used in every row). outs is a cell with one column vector for each
    %   result; status is an int32 column (0 good, 1 invalid_input, 2 out_of_range, 3 no_value).
    %   A failed row has NaN results and a status that is not 0. Input columns of other lengths
    %   throw ricemath:steam:invalid_input and write nothing.
    %
    %   [outs, status, stats] = ricemath_steam_bulk(name, x1, ..., 'Summary', true, ...) also gives
    %   the statistics, calculated by the library inside the same call. Optional named parameters,
    %   written after the input columns:
    %     'Summary'   true: statistics of result column 'Column'
    %     'Limits'    vector of at most 16 limits: rows below each and rows at or above
    %     'Histogram' [low high bins]
    %     'Groups'    group number 0 to 63 for each row (from row 'FirstRow')
    %     'Values'    false: outs holds empty columns; only the statistics are kept
    %     'Column'    result column to summarize (1 is the first); 'FirstRow' (default 0)
    %   stats is a struct with the fields summary (count, failed, mean, variance, std_dev, min_row,
    %   min, max_row, max; NaN when not defined), limits (struct with limit, below, at_or_above),
    %   histogram (struct with low, high, counts, below, above; empty when not asked for) and groups
    %   (cell of summaries). ricemath_steam_stats_merge(a, b) joins two of them.
    %
    % Copyright (c) 2026 Kevin J. Rice
    keys = {'Summary', 'Limits', 'Histogram', 'Groups', 'Values', 'Column', 'FirstRow'};
    first = numel(varargin) + 1;
    for i = 1:numel(varargin)
        if ischar(varargin{i})
            first = i;
            break
        end
    end
    cols = cellfun(@(x) double(x(:)), varargin(1:first - 1), 'UniformOutput', false);
    if first > numel(varargin)
        [outs, status] = ricemath_steam_mex('bulk', name, cols{:});
        return
    end
    opt = struct('Summary', false, 'Limits', [], 'Histogram', [], 'Groups', [], 'Values', true, ...
                 'Column', 1, 'FirstRow', 0);
    pairs = varargin(first:end);
    known = @(k) ischar(k) && any(strcmp(k, keys));
    if mod(numel(pairs), 2) ~= 0 || ~all(cellfun(known, pairs(1:2:end)))
        error('ricemath:steam:invalid_input', ...
              'the options are name and value pairs: %s', strjoin(keys, ', '));
    end
    for i = 1:2:numel(pairs)
        opt.(pairs{i}) = pairs{i + 1};
    end
    hist = double(opt.Histogram(:)');
    if ~isempty(hist) && (numel(hist) ~= 3 || ~(hist(1) < hist(2)) || hist(3) < 1)
        error('ricemath:steam:invalid_input', ...
              'Histogram needs [low high bins] with low < high and 1 or more bins');
    end
    req = struct('column', double(opt.Column) - 1, 'first_row', double(opt.FirstRow), ...
                 'limits', double(opt.Limits(:)'), 'bins', 0, 'low', 0, 'high', 0, ...
                 'group_ids', double(opt.Groups(:)'), 'values', logical(opt.Values));
    if ~isempty(hist)
        req.low = hist(1);
        req.high = hist(2);
        req.bins = hist(3);
    end
    [outs, status, raw] = ricemath_steam_mex('bulk_stats', name, req, cols{:});
    stats = ricemath_steam_stats_object(raw, ~isempty(hist));
end
