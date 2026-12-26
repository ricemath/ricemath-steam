% Copyright (c) 2026 Kevin J. Rice
% Statistics in the bulk call: each statistic equals a second pass over the stored results.
% Given rows with failed rows, when 'Summary' is asked for, then the summary equals a second pass.
%!test
%! t = 280 + (0:59)' * 5.3;
%! t(4:7:end) = -1;
%! [outs, status] = ricemath_steam_bulk('saturation_pressure', t);
%! good = find(status == 0);
%! v = outs{1}(good);
%! [~, ~, stats] = ricemath_steam_bulk('saturation_pressure', t, 'Summary', true);
%! s = stats.summary;
%! assert(numel(good) < numel(t));
%! assert([s.count s.failed], [numel(good), numel(t) - numel(good)]);
%! assert(s.mean, mean(v), 1e-12 * abs(mean(v)));
%! assert(s.std_dev, std(v), 1e-9 * std(v));
%! assert(s.min, min(v));
%! assert(s.max, max(v));
%! [~, imin] = min(v);
%! assert(s.min_row, good(imin) - 1);
% Given limits, a histogram and groups, then the counts equal a second pass.
%!test
%! t = 280 + (0:59)' * 5.3;
%! t(4:7:end) = -1;
%! [outs, status] = ricemath_steam_bulk('saturation_pressure', t);
%! v = outs{1}(status == 0);
%! g = mod((0:59)', 3);
%! [~, ~, st] = ricemath_steam_bulk('saturation_pressure', t, 'Limits', [0.01 1], ...
%!                                  'Histogram', [0 2 4], 'Groups', g);
%! assert(st.limits.limit, [0.01; 1]);
%! assert(st.limits.below, [sum(v < 0.01); sum(v < 1)]);
%! assert(st.limits.at_or_above, [sum(v >= 0.01); sum(v >= 1)]);
%! assert(sum(st.histogram.counts) + st.histogram.below + st.histogram.above, numel(v));
%! assert(st.histogram.counts, histc(v(v >= 0 & v < 2), [0 0.5 1 1.5 2])(1:4)(:));
%! assert(numel(st.groups), 3);
%! for k = 0:2
%!   gv = outs{1}(status == 0 & g == k);
%!   assert(st.groups{k + 1}.count, numel(gv));
%!   assert(st.groups{k + 1}.mean, mean(gv), 1e-12 * mean(gv));
%! end
% Given 'Values' false, then the result columns are empty and the statistics are the same.
%!test
%! t = linspace(280, 640, 100)';
%! [~, ~, a] = ricemath_steam_bulk('saturation_pressure', t, 'Summary', true);
%! [outs, status, b] = ricemath_steam_bulk('saturation_pressure', t, 'Summary', true, ...
%!                                          'Values', false);
%! assert(isempty(outs{1}) && numel(status) == 100);
%! assert(isequal(a.summary, b.summary));
% Given no option, then the call returns what it returned before.
%!test
%! t = [300; 400; 500];
%! [outs, status] = ricemath_steam_bulk('saturation_pressure', t);
%! assert(isequal(status, int32([0; 0; 0])));
%! assert(outs{1}(2) == ricemath_steam_call('saturation_pressure', 400));
% Given a statistics struct, when its fields are read by name, then they have the documented names.
%!test
%! [~, ~, st] = ricemath_steam_bulk('saturation_pressure', [300; 400], 'Summary', true, ...
%!                                  'Limits', 1, 'Histogram', [0 2 2], 'Groups', [0; 0]);
%! assert(fieldnames(st.summary)', {'count', 'failed', 'mean', 'variance', 'std_dev', ...
%!                                   'min_row', 'min', 'max_row', 'max'});
%! assert(fieldnames(st.limits)', {'limit', 'below', 'at_or_above'});
%! assert(fieldnames(st.histogram)', {'low', 'high', 'counts', 'below', 'above'});
% Given two parts, when the merge function joins them, then the result equals the joined input.
%!test
%! t = 280 + (0:59)' * 5.3;
%! t(4:7:end) = -1;
%! call = @(x) nthargout(3, @ricemath_steam_bulk, 'saturation_pressure', x, 'Summary', true, ...
%!                       'Limits', [0.01 1], 'Histogram', [0 2 4]);
%! a = call(t(1:25));
%! b = call(t(26:60));
%! whole = call(t);
%! m = ricemath_steam_stats_merge(a, b);
%! assert(m.summary.count, whole.summary.count);
%! assert(m.summary.failed, whole.summary.failed);
%! assert(m.summary.mean, whole.summary.mean, 1e-12 * whole.summary.mean);
%! assert(m.summary.variance, whole.summary.variance, 1e-9 * whole.summary.variance);
%! assert(m.summary.min, whole.summary.min);
%! assert(m.summary.max, whole.summary.max);
%! assert(m.limits, whole.limits);
%! assert(m.histogram.counts, whole.histogram.counts);
%! [~, ~, other] = ricemath_steam_bulk('saturation_pressure', t, 'Limits', 5);
%! fail('ricemath_steam_stats_merge(a, other)', 'shapes differ');
% Given empty or all-failed input, then no value is invented.
%!test
%! [~, ~, st] = ricemath_steam_bulk('saturation_pressure', zeros(0, 1), 'Summary', true);
%! assert(st.summary.count, 0);
%! assert(isnan(st.summary.mean) && isnan(st.summary.min));
%! [~, ~, st] = ricemath_steam_bulk('saturation_pressure', [-1; -2], 'Summary', true);
%! assert([st.summary.count st.summary.failed], [0 2]);
% Given 1000 rows with statistics, then the library is called once.
%!test
%! before = ricemath_steam_mex('bulk_calls');
%! t = linspace(280, 640, 1000)';
%! [~, ~, st] = ricemath_steam_bulk('saturation_pressure', t, 'Summary', true);
%! assert(ricemath_steam_mex('bulk_calls') - before == 1);
%! assert(st.summary.count, 1000);
