function test_replay()
    % TEST_REPLAY compare every native fixture result through the public wrappers.
    % Copyright (c) 2026 Kevin J. Rice
    path = getenv('RICEMATH_STEAM_RESULTS');
    assert(~isempty(path), 'RICEMATH_STEAM_RESULTS must name the Rust results file');
    fid = fopen(path, 'r');
    assert(fid >= 0, 'RICEMATH_STEAM_RESULTS cannot be opened');
    cleanup = onCleanup(@() fclose(fid));
    tokens = regexp(fileread('wasm/src/lib.rs'), '^\s*\(c"([^"]+)"', 'tokens', 'lineanchors');
    names = cellfun(@(t) t{1}, tokens, 'UniformOutput', false);
    % The newest wasm functions follow the shared 30; the shared file has no row for them.
    names = names(~ismember(names, {'dielectric_constant', 'refractive_index', ...
                                    'region2_metastable', 'thermal_conductivity_rho_t', ...
                                    'state_px', 'state_tx', 'state_ts', 'state_tv', ...
                                    'state_trho', 'state_pv', 'state_hs', 'pressures_ts', ...
                                    'ionization_pkw', 'ionization_pkw_pt', ...
                                    'ionization_pkw_saturated_liquid', 'neutral_ph', ...
                                    'steam_state'}));
    wrappers = cellfun(@(n) str2func(['ricemath.steam.', n]), names, 'UniformOutput', false);
    seen = false(size(names));
    counts = [0, 0];
    differences = {};
    failures = 0;
    last = -1;
    line_number = 0;
    started = tic();
    while true
        line = fgetl(fid);
        if ~ischar(line)
            break
        end
        line_number = line_number + 1;
        if strncmp(line, 'END ', 4)
            assert(last == -1, 'duplicate END');
            last = str2double(line(5:end));
            continue
        end
        assert(last == -1, 'row after END');
        f = strsplit(line, sprintf('\t'), 'collapsedelimiters', false);
        assert(numel(f) == 8 && strcmp(f{1}, 'R'), 'malformed R line');
        id = str2double(f{3}) + 1;
        assert(id >= 1 && id <= numel(names) && fix(id) == id, 'bad function number');
        seen(id) = true;
        counts(1 + strcmp(f{2}, 'f32')) = counts(1 + strcmp(f{2}, 'f32')) + 1;
        why = compare_row(wrappers{id}, f);
        if ~isempty(why)
            failures = failures + 1;
            if numel(differences) < 10
                differences{end + 1} = sprintf('line %d %s (%s): %s', ...
                                               line_number, names{id}, f{4}, why);
            end
        end
    end
    fprintf('MATLAB replay: %d f64 + %d f32 = %d rows, %d differences, %.3f s\n', ...
            counts(1), counts(2), sum(counts), failures, toc(started));
    for k = 1:numel(differences)
        fprintf('%s\n', differences{k});
    end
    assert(sum(counts) == last && last > 0, 'row count differs from END');
    assert(all(seen), 'a native function has no line');
    bound = ricemath_steam_mex('functions');
    additions = {'thermal_conductivity', 'thermal_conductivity_rho_t', ...
                 'region2_metastable', 'dielectric_constant', 'refractive_index', ...
                 'state_px', 'state_tx', 'state_tv', 'state_trho', 'state_pv', 'state_hs', ...
                 'state_ts', 'pressures_ts', 'ionization_pkw', 'ionization_pkw_pt', ...
                 'ionization_pkw_saturated_liquid', 'neutral_ph', 'property'};
    assert(isequal(sort([names, additions]), sort(bound)), ...
           'every bound function must have a native line or an addition test');
    assert(failures == 0, 'fixture replay differs from Rust');
end

function why = compare_row(wrapper, f)
    % Compare statuses, absent fields, and every widened result bit, including NaNs.
    why = '';
    try
        args = from_hex(f{5});
        if strcmp(f{2}, 'f32')
            args = single(args);
        else
            assert(strcmp(f{2}, 'f64'), 'unknown float type');
        end
        args = num2cell(args);
        [r, err] = wrapper(args{:});
        status = 0;
        field = '-';
        values = [];
        if isempty(err)
            if isstruct(r)
                r = cell2mat(struct2cell(r));
            end
            values = double(r(:));
        else
            assert(isempty(r), 'error result must be empty');
            status = err.status;
            assert(err.code == status && err.set == 0, 'detail code or set differs');
            assert(isequal(sort(fieldnames(err)), ...
                           sort({'status'; 'kind_name'; 'message'; 'code'; ...
                                 'set'; 'field'; 'reason'})), 'detail presence differs');
            if ~isempty(err.field)
                field = err.field;
            end
        end
        assert(status == str2double(f{7}), 'status differs');
        assert(strcmp(field, f{8}), 'detail field differs');
        assert(isequal(num2hex(values), num2hex(from_hex(f{6}))), 'result bits differ');
    catch ex
        why = ex.message;
    end
end

function values = from_hex(text)
    % A dash means no values; never pass it to the hex decoder.
    values = [];
    if ~strcmp(text, '-')
        parts = strsplit(text, ',');
        assert(all(cellfun(@numel, parts) == 16), 'bad hexadecimal width');
        values = hex2num(char(parts));
    end
end

% Given all R lines, when replayed, then status, bits, field and coverage match.
%!test
%! test_replay();

% Given no results path, when replay starts, then it names the missing variable.
%!test
%! saved = getenv('RICEMATH_STEAM_RESULTS');
%! restore = onCleanup(@() setenv('RICEMATH_STEAM_RESULTS', saved));
%! setenv('RICEMATH_STEAM_RESULTS', '');
%! failed = false;
%! try
%!     test_replay();
%! catch ex
%!     failed = true;
%!     assert(~isempty(strfind(ex.message, 'RICEMATH_STEAM_RESULTS')));
%! end
%! assert(failed);
