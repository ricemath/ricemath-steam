function archive = build_pkg(out_dir, mex_file)
    % BUILD_PKG stage an Octave binary package below out_dir, outside the checkout.
    %   archive = build_pkg(out_dir, mex_file) returns the absolute tar.gz filename.
    %   The MEX binary must have been built for the installing Octave and platform.
    %
    % Copyright (c) 2026 Kevin J. Rice
    root = fileparts(fileparts(fileparts(mfilename('fullpath'))));
    out_dir = canonicalize_file_name(make_output(out_dir));
    assert(~strcmp(out_dir, root) && ...
           ~strncmp(out_dir, [root, filesep()], numel(root) + 1), ...
           'build_pkg: output directory must be outside the checkout');
    assert(isfile(mex_file), 'build_pkg: MEX file does not exist');
    description = fileread(fullfile(root, 'matlab', 'pkg', 'DESCRIPTION'));
    version = regexp(description, 'Version: ([^\n]+)', 'tokens', 'once');
    cargo = regexp(fileread(fullfile(root, 'Cargo.toml')), ...
                   'version\s*=\s*"([^"]+)"', 'tokens', 'once');
    assert(strcmp(version{1}, cargo{1}), 'build_pkg: DESCRIPTION version differs from Cargo');
    stage = tempname(out_dir);
    mkdir(stage);
    cleanup = onCleanup(@() rmdir(stage, 's'));
    name = ['ricemath-steam-', version{1}];
    package = fullfile(stage, name);
    mkdir(package);
    inst = fullfile(package, 'inst');
    copyfile(fullfile(root, 'matlab', 'src'), inst);
    copyfile(fullfile(root, 'matlab', 'generated', '+ricemath'), ...
             fullfile(inst, '+ricemath'));
    copyfile(mex_file, fullfile(inst, ['ricemath_steam_mex.', mexext()]));
    copyfile(fullfile(root, 'matlab', 'pkg', 'DESCRIPTION'), package);
    copyfile(fullfile(root, 'LICENSE-MIT'), fullfile(package, 'COPYING'));
    copyfile(fullfile(root, 'LICENSE-APACHE'), package);
    copyfile(fullfile(root, 'LICENSE-MIT'), package);
    generator = fullfile(root, 'tools', 'matlab', 'gen_mex.py');
    quoted = strrep(generator, '''', '''"''"''');
    [status, names] = system(['python3 -I ''', quoted, ''' --list']);
    assert(status == 0, 'build_pkg: cannot list generated functions');
    fid = fopen(fullfile(package, 'INDEX'), 'w');
    assert(fid >= 0, 'build_pkg: cannot write INDEX');
    close_index = onCleanup(@() fclose(fid));
    fprintf(fid, 'ricemath-steam >> Water and steam properties\nThermodynamics\n');
    for name = strsplit(strtrim(names), sprintf('\n'))
        fprintf(fid, ' ricemath.steam.%s\n', name{1});
    end
    fprintf(fid, ' ricemath.steam.version\n');
    clear close_index;
    archive = fullfile(out_dir, ['ricemath-steam-', version{1}, '.tar.gz']);
    tar(archive, {['ricemath-steam-', version{1}]}, stage);
end

function directory = make_output(directory)
    % Make an external directory only after checking its nearest existing parent.
    absolute = make_absolute_filename(directory);
    parent = absolute;
    while ~isfolder(parent)
        parent = fileparts(parent);
    end
    root = fileparts(fileparts(fileparts(mfilename('fullpath'))));
    parent = canonicalize_file_name(parent);
    assert(~strcmp(parent, root) && ...
           ~strncmp(parent, [root, filesep()], numel(root) + 1), ...
           'build_pkg: output directory must be outside the checkout');
    [ok, message] = mkdir(absolute);
    assert(ok, message);
    directory = absolute;
end
