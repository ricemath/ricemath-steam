% Copyright (c) 2026 Kevin J. Rice
% Given a package archive, when installed locally, then it loads without checkout paths.
%!test
%! original_path = path();
%! original_dir = pwd();
%! work = tempname();
%! mkdir(work);
%! old_config = getenv('XDG_CONFIG_HOME');
%! setenv('XDG_CONFIG_HOME', fullfile(work, 'config'));
%! config_cleanup = onCleanup(@() setenv('XDG_CONFIG_HOME', old_config));
%! [old_prefix, old_arch] = pkg('prefix');
%! old_list = pkg('local_list');
%! mkdir(fileparts(old_list));
%! unwind_protect
%!     cleanup = onCleanup(@() rmdir(work, 's'));
%!     entries = strsplit(original_path, pathsep());
%!     entries = cellfun(@make_absolute_filename, entries, 'UniformOutput', false);
%!     path(strjoin(entries, pathsep()));
%!     addpath(fullfile(original_dir, 'matlab', 'pkg'));
%!     mex_file = fullfile(original_dir, 'target', 'matlab', ...
%!                         ['ricemath_steam_mex.', mexext()]);
%!     archive = build_pkg(work, mex_file);
%!     assert(isfile(archive));
%!     unpacked = fullfile(work, 'unpacked');
%!     mkdir(unpacked);
%!     untar(archive, unpacked);
%!     packages = dir(fullfile(unpacked, 'ricemath-steam-*'));
%!     package = fullfile(unpacked, packages(1).name);
%!     for file = {'DESCRIPTION', 'INDEX', 'COPYING', 'LICENSE-MIT', 'LICENSE-APACHE'}
%!         assert(isfile(fullfile(package, file{1})));
%!     end
%!     index = fileread(fullfile(package, 'INDEX'));
%!     for name = ricemath_steam_mex('functions')
%!         assert(~isempty(strfind(index, [' ricemath.steam.', name{1}, sprintf('\n')])));
%!         assert(isfile(fullfile(package, 'inst', '+ricemath', '+steam', [name{1}, '.m'])));
%!     end
%!     % Only archive, unpacked, config and dot entries remain; staging was removed.
%!     assert(numel(dir(work)), 5);
%!     rejected = false;
%!     forbidden = fullfile(original_dir, 'matlab', 'pkg', 'must_not_be_created');
%!     try
%!         build_pkg(forbidden, mex_file);
%!     catch ex
%!         rejected = true;
%!         assert(~isempty(strfind(ex.message, 'outside the checkout')));
%!     end
%!     assert(rejected && ~isfolder(forbidden));
%!     pkg('prefix', fullfile(work, 'installed'), fullfile(work, 'arch'));
%!     pkg('local_list', fullfile(work, 'octave_packages'));
%!     rmpath(fullfile(original_dir, 'matlab', 'src'), ...
%!             fullfile(original_dir, 'matlab', 'generated'), ...
%!             fullfile(original_dir, 'target', 'matlab'));
%!     cd(work);
%!     pkg('install', '-local', archive);
%!     clear ricemath_steam_mex ricemath_steam_call;
%!     pkg('load', 'ricemath-steam');
%!     assert(strncmp(which('ricemath_steam_mex'), work, numel(work)));
%!     r = ricemath.steam.region1(3, 300);
%!     assert(r.p, 3);
%!     assert(isfinite(r.h));
%!     version = regexp(fileread(fullfile(original_dir, 'Cargo.toml')), ...
%!                      'version\s*=\s*"([^"]+)"', 'tokens', 'once');
%!     assert(ricemath.steam.version(), version{1});
%!     pkg('uninstall', '-local', 'ricemath-steam');
%! unwind_protect_cleanup
%!     cd(original_dir);
%!     pkg('prefix', old_prefix, old_arch);
%!     pkg('local_list', old_list);
%!     path(original_path);
%!     clear ricemath_steam_mex ricemath_steam_call cleanup;
%! end_unwind_protect
