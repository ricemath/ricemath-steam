% Copyright (c) 2026 Kevin J. Rice
% Given the document, when the example runs, then its script and output match exactly.
%!function compare_lines(actual, expected, label)
%! a = strsplit(actual, sprintf('\n'), 'collapsedelimiters', false);
%! b = strsplit(expected, sprintf('\n'), 'collapsedelimiters', false);
%! for k = 1:max(numel(a), numel(b))
%!     assert(k <= numel(a) && k <= numel(b) && strcmp(a{k}, b{k}), ...
%!            '%s differs at line %d', label, k);
%! end
%!endfunction

%!test
%! doc = fileread('docs/matlab.md');
%! script = fileread('matlab/examples/example.m');
%! block = regexp(doc, '```matlab\n([\s\S]*?)```', 'tokens');
%! assert(any(cellfun(@(b) strcmp(b{1}, script), block)), ...
%!        'docs/matlab.md MATLAB block must equal matlab/examples/example.m');
%! marker = '<!-- expected output of matlab/examples/example.m -->';
%! output = regexp(doc, [marker, '\s*```text\n([\s\S]*?)```'], 'tokens', 'once');
%! assert(~isempty(output), 'missing documented example output');
%! actual = evalc(script);
%! compare_lines(actual, output{1}, 'docs/matlab.md example output');
%! [status, names] = system('python3 -I tools/matlab/gen_mex.py --list');
%! assert(status, 0);
%! for name = strsplit(strtrim(names), sprintf('\n'))
%!     assert(~isempty(strfind(doc, ['ricemath.steam.', name{1}, '('])), ...
%!            'docs/matlab.md missing function %s', name{1});
%! end

% Given a changed output line, when compared, then the diagnostic names that line.
%!test
%! caught = false;
%! try
%!     compare_lines(sprintf('first\nchanged\n'), sprintf('first\noriginal\n'), 'example');
%! catch ex
%!     caught = true;
%!     assert(strcmp(ex.message, 'example differs at line 2'));
%! end
%! assert(caught);

% Given each function example in the page, when it runs, then its printed result equals the page.
%!test
%! doc = fileread('docs/matlab.md');
%! pairs = regexp(doc, '```matlab\n([^`]*?)```\s*Printed result:\s*```text\n([^`]*?)```', 'tokens');
%! assert(numel(pairs) >= 33, 'docs/matlab.md: too few examples');
%! for k = 1:numel(pairs)
%!     compare_lines(evalc(pairs{k}{1}), pairs{k}{2}, sprintf('docs/matlab.md example %d', k));
%! end
