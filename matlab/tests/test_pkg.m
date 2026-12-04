function test_pkg()
    % Install in isolation so a checkout binding cannot satisfy the package call.
    % Copyright (c) 2026 Kevin J. Rice
    root = fileparts(fileparts(fileparts(mfilename('fullpath'))));
    saved_path = path();
    [prefix, archprefix] = pkg('prefix');
    list = pkg('local_list');
    folder = tempname();
    mkdir(folder);
    cleanup = onCleanup(@() restore_package(folder, saved_path, prefix, archprefix, list));
    addpath(fullfile(root, 'matlab', 'pkg'));
    archive = build_pkg(fullfile(folder, 'build'), which('ricemath_graphinvariants_mex'));
    assert(exist(archive, 'file'), 2);
    pkg('prefix', fullfile(folder, 'installed'), fullfile(folder, 'arch'));
    pkg('local_list', fullfile(folder, 'packages'));
    pkg('install', '-local', archive);
    rmpath(fullfile(root, 'matlab', 'src'), fullfile(root, 'matlab', 'generated'), ...
           fileparts(which('ricemath_graphinvariants_mex')));
    clear ricemath_graphinvariants_mex;
    pkg('load', 'ricemath-graphinvariants');
    loaded = which('ricemath_graphinvariants_mex');
    assert(strncmp(loaded, folder, numel(folder)), 'MEX must load from temporary package');
    wrapper = which('ricemath.graphinvariants.graph_path');
    assert(strncmp(wrapper, folder, numel(folder)), 'Wrapper must load from package');
    g = ricemath.graphinvariants.graph_path(4);
    assert(ricemath.graphinvariants.diameter(g), uint64(3));
    pkg('unload', 'ricemath-graphinvariants');
    pkg('uninstall', '-local', 'ricemath-graphinvariants');
end

function restore_package(folder, saved_path, prefix, archprefix, list)
    % Restore caller state on success or failure and remove only this test's folder.
    clear ricemath_graphinvariants_mex;
    pkg('prefix', prefix, archprefix);
    pkg('local_list', list);
    path(saved_path);
    if exist(folder, 'dir')
        rmdir(folder, 's');
    end
end

%!test
%! test_pkg();
