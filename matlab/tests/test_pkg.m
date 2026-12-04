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
%! unwind_protect
%!     cleanup = onCleanup(@() rmdir(work, 's'));
%!     addpath(fullfile(original_dir, 'matlab', 'pkg'));
%!     mex_file = fullfile(original_dir, 'target', 'matlab', ...
%!                         ['ricemath_steam_mex.', mexext()]);
%!     archive = build_pkg(work, mex_file);
%!     assert(isfile(archive));
%!     pkg('prefix', fullfile(work, 'installed'), fullfile(work, 'arch'));
%!     pkg('local_list', fullfile(work, 'octave_packages'));
%!     pkg('install', '-local', archive);
%!     rmpath(fullfile(original_dir, 'matlab', 'src'), ...
%!             fullfile(original_dir, 'matlab', 'generated'), ...
%!             fullfile(original_dir, 'target', 'matlab'));
%!     cd(work);
%!     clear ricemath_steam_mex ricemath_steam_call;
%!     pkg('load', 'ricemath-steam');
%!     assert(strncmp(which('ricemath_steam_mex'), work, numel(work)));
%!     r = ricemath.steam.region1(3, 300);
%!     assert(r.p, 3);
%!     assert(isfinite(r.h));
%!     assert(ricemath.steam.version(), '0.1.0');
%!     pkg('uninstall', '-local', 'ricemath-steam');
%! unwind_protect_cleanup
%!     cd(original_dir);
%!     pkg('prefix', old_prefix, old_arch);
%!     pkg('local_list', old_list);
%!     path(original_path);
%!     clear ricemath_steam_mex ricemath_steam_call cleanup;
%! end_unwind_protect
