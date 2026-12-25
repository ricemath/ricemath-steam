function test_pairs()
    % TEST_PAIRS replay the state-pair and ionization reference files and test invalid input.
    % Copyright (c) 2026 Kevin J. Rice
    check_states();
    check_ionization();
    check_invalid();
end

function check_states()
    % Rows of tests/data/state_pairs.tsv: kind, region or quality, p, t, v, u, h, s.
    fid = fopen('tests/data/state_pairs.tsv', 'r');
    assert(fid >= 0, 'reference file state_pairs.tsv cannot be opened');
    cleanup = onCleanup(@() fclose(fid));
    matched = 0;
    while true
        line = fgetl(fid);
        if ~ischar(line)
            break
        end
        if isempty(line) || line(1) == '#' || strncmp(line, 'kind', 4)
            continue
        end
        f = strsplit(line, sprintf('\t'), 'collapsedelimiters', false);
        wet = strcmp(f{1}, 'wet');
        x = str2double(f{2});
        v = cellfun(@str2double, f(3:8));
        p = v(1);
        t = v(2);
        vol = v(3);
        h = v(5);
        s = v(6);
        if wet
            matched = matched + same_state(ricemath.steam.state_tx(t, x), p, t, 1e-8);
            matched = matched + same_state(ricemath.steam.state_px(p, x), p, t, 1e-8);
        end
        [r, err] = ricemath.steam.state_tv(t, vol);
        if isempty(err)
            matched = matched + same_state(r, p, t, 1e-8);
        end
        [r, err] = ricemath.steam.state_trho(t, 1 / vol);
        if isempty(err)
            matched = matched + same_state(r, p, t, 1e-8);
        end
        [r, err] = ricemath.steam.state_hs(h, s);
        if isempty(err)
            ok = abs(r.h - h) <= 1e-7 * max(abs(h), 1);
            ok = ok && abs(r.s - s) <= 1e-7 * max(abs(s), 1);
            assert(ok, 'state_hs does not keep its pair');
        end
        [r, err] = ricemath.steam.state_pv(p, vol);
        if isempty(err)
            assert(abs(r.v - vol) <= 1e-7 * vol, 'state_pv does not keep its pair');
        end
        [r, err] = ricemath.steam.state_ts(t, s);
        if isempty(err)
            assert(abs(r.s - s) <= 1e-7 * max(abs(s), 0.461526), 'state_ts does not keep its pair');
        end
    end
    assert(matched > 400, sprintf('too few states matched: %d', matched));
    cold = ricemath.steam.region1(2, 275);
    pair = ricemath.steam.pressures_ts(275, cold.s);
    assert(abs(pair(1) - 2) < 1e-8 && pair(2) > 10, 'pressures_ts gives both roots');
    % property by code: Pressure 1, Temperature 0, Density 5, Enthalpy 2
    st = ricemath.steam.region1(3, 300);
    assert(abs(ricemath.steam.property(5, 1, 3, 0, 300) - st.rho) <= 1e-9 * st.rho);
    assert(abs(ricemath.steam.property(2, 1, 3, 0, 300) - st.h) <= 1e-9 * st.h);
end

function ok = same_state(r, p, t, tol)
    assert(abs(r.p - p) <= tol * p && abs(r.t - t) <= tol * t, 'state differs from the reference');
    ok = 1;
end

function check_ionization()
    fid = fopen('tests/data/ionization_reference.tsv', 'r');
    assert(fid >= 0, 'reference file ionization_reference.tsv cannot be opened');
    cleanup = onCleanup(@() fclose(fid));
    grid = 0;
    while true
        line = fgetl(fid);
        if ~ischar(line)
            break
        end
        f = strsplit(line, sprintf('\t'), 'collapsedelimiters', false);
        if ~strcmp(f{1}, 'grid')
            continue
        end
        v = cellfun(@str2double, f(2:4));
        r = ricemath.steam.ionization_pkw(v(1), v(2) * 1000);
        assert(abs(r - v(3)) <= 1e-12 * abs(v(3)), 'ionization_pkw differs from the reference');
        grid = grid + 1;
    end
    assert(grid == 200, 'grid rows of the ionization reference');
    pkw = ricemath.steam.ionization_pkw_pt(0.1, 300);
    assert(abs(ricemath.steam.neutral_ph(0.1, 300) - pkw / 2) <= 1e-12);
    assert(isfinite(ricemath.steam.ionization_pkw_saturated_liquid(400)));
end

function check_invalid()
    [r, err] = ricemath.steam.state_hs(NaN, 1);
    assert(isempty(r) && strcmp(err.kind_name, 'invalid_input'), 'state_hs NaN');
    [r, err] = ricemath.steam.state_px(1, 2);
    assert(isempty(r) && ~isempty(err), 'state_px quality above 1');
    [r, err] = ricemath.steam.ionization_pkw(NaN, 1000);
    assert(isempty(r) && strcmp(err.kind_name, 'invalid_input'), 'ionization_pkw NaN');
    [r, err] = ricemath.steam.property(99, 1, 3, 0, 300);
    assert(isempty(r) && ~isempty(err), 'property unknown code');
end

%!test
%! test_pairs();
