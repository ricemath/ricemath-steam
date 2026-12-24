function test_uncertain()
    % TEST_UNCERTAIN Octave tests of struct inputs with value and std_dev (uncertain calls).
    %   Run by run_tests.m through test() from the repository root. The reference values come
    %   from tests/data/uncertain_reference.tsv (50-digit mpmath derivatives).
    %
    % Copyright (c) 2026 Kevin J. Rice
end

%!function s = in(value, std_dev)
%!  s = struct('value', value, 'std_dev', std_dev);
%!endfunction

%!test
%! % Given plain numbers, when state_pt runs, then the result is a struct of doubles, no gradient.
%! r = ricemath.steam.state_pt(10, 500);
%! assert(isa(r.h, 'double') && ~isstruct(r.h));
%! s = ricemath.steam.state_pt(single(10), single(500));
%! assert(isa(s.h, 'single'));
%! assert(ricemath.steam.saturation_temperature(10), 584.1495, 1e-4);

%!test
%! % Given structs mixed with plain numbers, when state_pt runs, then values keep the plain bits.
%! plain = ricemath.steam.state_pt(10, 500);
%! r = ricemath.steam.state_pt(in(10, 0.01), 500);
%! assert(r.h.value == plain.h);
%! assert(r.rho.value == plain.rho);
%! g = r.h.gradient;
%! assert(numel(g), 2);
%! assert(r.h.std_dev, abs(g(1)) * 0.01, 1e-12);
%! two = ricemath.steam.state_pt(in(10, 0.01), in(500, 0.5));
%! assert(two.h.std_dev, sqrt((two.h.gradient(1) * 0.01)^2 + (two.h.gradient(2) * 0.5)^2), 1e-12);
%! one = ricemath.steam.saturation_temperature(in(10, 0.1));
%! assert(fieldnames(one)', {'value', 'std_dev', 'gradient'});

%!test
%! % Given all inputs exact, when a function runs, then std_dev is 0 for every output.
%! r = ricemath.steam.state_pt(in(10, 0), in(500, 0));
%! assert(r.h.std_dev, 0);
%! assert(r.cp.std_dev, 0);

%!test
%! % Given tests/data/uncertain_reference.tsv, when the uncertain calls run, then they agree.
%! warning('off', 'ricemath:steam:near_limit');
%! rows = strsplit(strtrim(fileread('tests/data/uncertain_reference.tsv')), sprintf('\n'));
%! checked = 0;
%! for j = 1:numel(rows)
%!     f = strsplit(rows{j}, sprintf('\t'));
%!     if rows{j}(1) == '#'
%!         continue
%!     end
%!     name = f{1};
%!     if strcmp(name, 'conductivity_background')
%!         name = 'thermal_conductivity_background';
%!     end
%!     x = str2double(strsplit(f{2}, ','));
%!     args = arrayfun(@(v) struct('value', v, 'std_dev', 0), x, 'UniformOutput', false);
%!     args{end} = struct('value', x(end), 'std_dev', 0);
%!     r = ricemath.steam.(name)(args{:});
%!     k = str2double(f{3});
%!     if isfield(r, 'gradient')
%!         rec = r;
%!     else
%!         names = fieldnames(r);
%!         rec = r.(names{k + 1});
%!     end
%!     tol = 1e-9 * max(1, abs(str2double(f{4})));
%!     assert(rec.value, str2double(f{4}), tol);
%!     want = str2double(f(5:end));
%!     assert(rec.gradient, want, 1e-9 * max(1, max(abs(want))));
%!     assert(rec.std_dev, 0);
%!     checked = checked + 1;
%! end
%! assert(checked > 300);

%!error <std_dev> ricemath.steam.state_pt(in(10, -1), 500)
%!error <std_dev> ricemath.steam.state_pt(in(10, Inf), 500)
%!error <std_dev> ricemath.steam.state_pt(in(10, NaN), 500)
%!error <std_dev> ricemath.steam.state_pt([in(10, 1), in(10, 1)], 500)
%!error <out of range p> ricemath.steam.state_pt(in(1000, 1), 500)

%!test
%! % Given a bad std_dev, when a function runs, then the identifier names invalid_std_dev.
%! try
%!     ricemath.steam.state_pt(in(10, -1), 500);
%!     assert(false);
%! catch err
%!     assert(err.identifier, 'ricemath:steam:invalid_std_dev');
%! end

%!test
%! % Given a nominal value within 2 std_dev of a limit, when it runs, then warning is called.
%! lastwarn('');
%! r = ricemath.steam.state_pt(in(0.001, 0.01), in(400, 1));
%! [msg, id] = lastwarn();
%! assert(id, 'ricemath:steam:near_limit');
%! assert(~isempty(strfind(msg, "'p'")));
%! assert(r.p.near_limit, 'p');
%! assert(isfinite(r.h.value));

%!test
%! % Given a CORNER seam (s <= 0.01 u), when state_pt runs, then h has std_dev and near_limit.
%! r = ricemath.steam.state_pt(in(1.0, 0.001), in(1073.15, 0.5));
%! assert(isfield(r.h, 'near_limit'));
%! assert(isfinite(r.h.std_dev) && r.h.std_dev > 0);
%! assert(isfield(r, 'unavailable') && isfield(r.unavailable, 'cp'));

%!test
%! % Given a JUMP seam, when state_pt runs, then outputs are left out and the reason is given.
%! r = ricemath.steam.state_pt(in(10, 0.01), in(584.15, 1));
%! assert(isfield(r, 'unavailable'));
%! assert(~isfield(r, 'rho'));
%! assert(~isempty(r.unavailable.rho));
%! assert(isfield(r, 'p') && r.p.value == 10);
