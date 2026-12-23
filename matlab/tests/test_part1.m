function test_part1()
    % TEST_PART1 Octave tests of the MEX gateway and the wrappers of ricemath.steam (part 1).
    %   Run by run_tests.m through test() from the repository root. The expected bits come from one
    %   Rust run (cargo run -p ricemath-steam-wasm --example fixture_results); the file named by
    %   RICEMATH_STEAM_RESULTS holds them. Function numbers 3, 5 and 24 are region1,
    %   saturation_pressure and thermal_coefficients_pt in the table of the wasm crate.
    %
    % Copyright (c) 2026 Kevin J. Rice
end

%!function [args, bits] = rust_row(id, tag)
%!  fid = fopen(getenv('RICEMATH_STEAM_RESULTS'), 'r');
%!  assert(fid > 0, 'RICEMATH_STEAM_RESULTS must name the Rust results file');
%!  f = {};
%!  while isempty(f) || ~strcmp(f{1}, 'R') || ~strcmp(f{2}, tag) || str2double(f{3}) ~= id ...
%!        || ~strcmp(f{7}, '0')
%!    line = fgetl(fid);
%!    assert(ischar(line), 'no Rust row for the function');
%!    f = strsplit(line, "\t");
%!    f(end + 1:8) = {''};
%!  end
%!  fclose(fid);
%!  bytes = uint8(hex2dec(reshape(strrep(f{5}, ',', ''), 2, [])'));
%!  args = typecast(reshape(flipud(reshape(bytes, 8, [])), 1, []), 'double');
%!  bits = f{6};
%!endfunction

%!function h = hexbits(x)
%!  bytes = reshape(typecast(double(x(:))', 'uint8'), 8, []);
%!  h = lower(reshape(dec2hex(flipud(bytes)(:), 2)', 1, []));
%!  h = strjoin(cellstr(reshape(h, 16, [])'), ',');
%!endfunction

%!function v = fieldvalues(s)
%!  names = fieldnames(s);
%!  v = zeros(1, numel(names));
%!  for k = 1:numel(names)
%!    v(k) = s.(names{k});
%!  end
%!endfunction

%!test
%! # Given the Rust bits of region1 (module region1), then the struct has the same bits.
%! [a, bits] = rust_row(3, 'f64');
%! r = ricemath.steam.region1(a(1), a(2));
%! assert(hexbits(fieldvalues(r)), bits);
%! assert(fieldnames(r)', {'p', 't', 'rho', 'v', 'u', 'h', 's', 'cp', 'cv', 'w'});

%!test
%! # Given the Rust bits of saturation_pressure (saturation line), then the scalar has them.
%! [a, bits] = rust_row(5, 'f64');
%! assert(hexbits(ricemath.steam.saturation_pressure(a(1))), bits);

%!test
%! # Given the Rust bits of thermal_coefficients_pt (coefficients), then the array has them.
%! [a, bits] = rust_row(24, 'f64');
%! r = ricemath.steam.thermal_coefficients_pt(a(1), a(2));
%! assert(size(r), [1 3]);
%! assert(hexbits(r), bits);

%!test
%! # Given a scalar t and an array p of size 2x3x2, then the result keeps the shape.
%! [a, ~] = rust_row(3, 'f64');
%! r = ricemath.steam.region1(repmat(a(1), [2 3 2]), a(2));
%! assert(size(r.h), [2 3 2]);
%! one = ricemath.steam.region1(a(1), a(2));
%! assert(r.h(:)', repmat(one.h, 1, 12));
%! [b, ~] = rust_row(5, 'f64');
%! assert(size(ricemath.steam.saturation_pressure(repmat(b(1), [3 1]))), [3 1]);

%!test
%! # Given single inputs, then the _f32 export runs and the result is single.
%! [a, ~] = rust_row(3, 'f64');
%! r = ricemath.steam.region1(single(a(1)), single(a(2)));
%! assert(class(r.h), 'single');

%!error id=ricemath:steam:invalid_input ricemath.steam.region1(NaN, 500)

%!error id=ricemath:steam:invalid_input ricemath.steam.region1([1 2], [1 2 3])

%!test
%! # Given Cargo.toml, then the version of the C library equals its package version.
%! tok = regexp(fileread('Cargo.toml'), 'version\s*=\s*"([^"]+)"', 'tokens', 'once');
%! assert(ricemath.steam.version(), tok{1});

%!test
%! # Given the generator list, then every name has a wrapper file and a MEX table entry.
%! [status, text] = system('python3 -I tools/matlab/gen_mex.py --list');
%! assert(status, 0);
%! names = strsplit(strtrim(text), "\n");
%! assert(numel(names), 35);
%! known = ricemath_steam_mex('functions');
%! for k = 1:numel(names)
%!   assert(isfile(fullfile('matlab', 'generated', '+ricemath', '+steam', [names{k} '.m'])));
%!   assert(any(strcmp(known, names{k})));
%! end

% Given invalid inputs to the new wrappers, each call reports invalid_input.
%!test
%! calls = {@() ricemath.steam.thermal_conductivity(-1, 300), ...
%!          @() ricemath.steam.thermal_conductivity_rho_t(-1, 650), ...
%!          @() ricemath.steam.region2_metastable(-1, 450), ...
%!          @() ricemath.steam.dielectric_constant(-1, 997), ...
%!          @() ricemath.steam.refractive_index(300, 997, -1)};
%! for k = 1:numel(calls)
%!     caught = false;
%!     try
%!         calls{k}();
%!     catch ex
%!         caught = true;
%!         assert(strcmp(ex.identifier, 'ricemath:steam:invalid_input'));
%!     end
%!     assert(caught);
%! end

% Given independent conductivity rows, both wrappers agree with their row tolerance.
%!test
%! lines = strsplit(fileread('tests/data/conductivity_critical.tsv'), sprintf('\n'));
%! checked = 0;
%! for k = 1:numel(lines)
%!     if isempty(lines{k}) || lines{k}(1) == '#' || strncmp(lines{k}, 'function', 8)
%!         continue
%!     end
%!     row = strsplit(lines{k}, sprintf('\t'));
%!     call = str2func(['ricemath.steam.', row{1}]);
%!     [got, err] = call(str2double(row{2}), str2double(row{3}));
%!     if strcmp(row{4}, '-')
%!         assert(isempty(err));
%!         expected = str2double(row{5});
%!         assert(abs(got - expected) <= str2double(row{6}) * abs(expected));
%!     else
%!         assert(~isempty(err));
%!     end
%!     checked = checked + 1;
%! end
%! assert(checked > 10);

% Given independent metastable rows, both precisions meet the per-field bounds.
%!test
%! for tag = {'', '_f32'}
%!     precision = 'double';
%!     if ~isempty(tag{1})
%!         precision = 'single';
%!     end
%!     lines = strsplit(fileread(['tests/data/region2_metastable', tag{1}, '.tsv']), sprintf('\n'));
%!     checked = 0;
%!     for k = 1:numel(lines)
%!         if isempty(lines{k}) || lines{k}(1) == '#' || strncmp(lines{k}, 'function', 8)
%!             continue
%!         end
%!         row = strsplit(lines{k}, sprintf('\t'));
%!         r = ricemath.steam.region2_metastable(cast(str2double(row{2}), precision), ...
%!                                             cast(str2double(row{3}), precision));
%!         parts = strsplit(row{1}, '.');
%!         bound = str2double(row{7}) * double(eps(precision)) * str2double(row{6});
%!         assert(abs(double(r.(parts{2})) - str2double(row{5})) <= bound);
%!         checked = checked + 1;
%!     end
%!     assert(checked > 10);
%! end
