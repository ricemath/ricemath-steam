function stats = ricemath_steam_stats_object(raw, has_histogram)
    % RICEMATH_STEAM_STATS_OBJECT the named fields of the statistics of the library (internal).
    %
    % Copyright (c) 2026 Kevin J. Rice
    stats = struct();
    stats.summary = rmfield(raw.summary, 'state');
    stats.limits = struct('limit', raw.limits, 'below', raw.below, 'at_or_above', raw.at_or_above);
    stats.histogram = [];
    if has_histogram
        stats.histogram = struct('low', raw.low, 'high', raw.high, 'counts', raw.counts, ...
                                 'below', raw.hist_below, 'above', raw.hist_above);
    end
    groups = cell(numel(raw.groups), 1);
    for k = 1:numel(groups)
        groups{k} = rmfield(raw.groups{k}, 'state');
    end
    stats.groups = groups;
    stats.raw_ = raw;
end
