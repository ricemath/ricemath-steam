function stats = ricemath_steam_stats_merge(a, b)
    % RICEMATH_STEAM_STATS_MERGE join the statistics of two parts of equal shape.
    %   stats = ricemath_steam_stats_merge(a, b) gives the statistics of the joined input. The
    %   library does the arithmetic. The shapes (limits, histogram edges and bins, groups) must be
    %   equal, else the call throws ricemath:steam:invalid_input.
    %
    % Copyright (c) 2026 Kevin J. Rice
    raw = ricemath_steam_mex('stats_merge', a.raw_, b.raw_);
    stats = ricemath_steam_stats_object(raw, ~isempty(a.histogram));
end
