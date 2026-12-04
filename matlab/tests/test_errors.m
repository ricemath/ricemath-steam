% Copyright (c) 2026 Kevin J. Rice
% Given invalid inputs, both output forms preserve each fixture error kind.
%!test
%! path = getenv('RICEMATH_STEAM_RESULTS');
%! assert(~isempty(path), 'RICEMATH_STEAM_RESULTS must name the Rust results file');
%! text = fileread(path);
%! tokens = regexp(fileread('wasm/src/lib.rs'), '^\s*\(c"([^"]+)"', 'tokens', 'lineanchors');
%! names = cellfun(@(t) t{1}, tokens, 'UniformOutput', false);
%! rows = strsplit(strtrim(text), sprintf('\n'));
%! cases = cell(2, 3);
%! for j = 1:numel(rows)
%!     f = strsplit(rows{j}, sprintf('\t'));
%!     if numel(f) ~= 8
%!         continue
%!     end
%!     kind = bitand(str2double(f{7}), 255);
%!     precision = 1 + strcmp(f{2}, 'f32');
%!     if kind >= 1 && kind <= 3 && isempty(cases{precision, kind})
%!         args = hex2num(char(strsplit(f{5}, ',')));
%!         if strcmp(f{2}, 'f32')
%!             args = single(args);
%!         end
%!         cases{precision, kind} = {str2func(['ricemath.steam.', names{str2double(f{3}) + 1}]), ...
%!                        num2cell(args), f{8}, str2double(f{7})};
%!     end
%! end
%! present = find(~cellfun(@isempty, cases));
%! assert(~isempty(present), 'fixtures must hold errors');
%! assert(isequal(~cellfun(@isempty, cases(1, :)), ~cellfun(@isempty, cases(2, :))), ...
%!        'each fixture error kind must be checked in both precisions');
%! kinds = {'invalid_input', 'out_of_range', 'no_value'};
%! prefixes = {'invalid input ', 'out of range ', 'no value: '};
%! for k = present(:)'
%!     c = cases{k};
%!     kind = ceil(k / 2);
%!     [r, err] = c{1}(c{2}{:});
%!     field = c{3};
%!     if strcmp(field, '-')
%!         field = '';
%!     end
%!     assert(isempty(r));
%!     assert(strcmp(err.kind_name, kinds{kind}));
%!     assert(strcmp(err.field, field));
%!     assert(bitand(err.status, 255), kind);
%!     assert(err.status, c{4});
%!     assert(err.code, err.status);
%!     assert(err.set, 0);
%!     prefix = prefixes{kind};
%!     if kind < 3
%!         prefix = [prefix, field, ': '];
%!     end
%!     assert(strcmp(err.message, [prefix, err.reason]));
%!     assert(sort(fieldnames(err)), ...
%!            sort({'status'; 'kind_name'; 'code'; 'set'; 'field'; 'reason'; 'message'}));
%!     thrown = false;
%!     try
%!         r = c{1}(c{2}{:});
%!     catch ex
%!         thrown = true;
%!         assert(strcmp(ex.identifier, ['ricemath:steam:', kinds{kind}]));
%!         assert(strcmp(ex.message, err.message));
%!     end
%!     assert(thrown);
%! end

% Given success or an array containing an error, the two-output form is complete.
%!test
%! [r, err] = ricemath.steam.region1(single(3), single(300));
%! assert(isempty(err));
%! assert(isa(r.h, 'single'));
%! [r, err] = ricemath.steam.region1([3, NaN], 300);
%! assert(isempty(r));
%! assert(strcmp(err.field, 'p'));
%! assert(err.status, 257);
