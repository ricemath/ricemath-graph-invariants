function test_pkg(folder, archive)
    % Install in isolation so a checkout binding cannot satisfy the package call.
    % Copyright (c) 2026 Kevin J. Rice
    if nargin == 2
        install_package(folder, archive);
        return
    end
    root = fileparts(fileparts(fileparts(mfilename('fullpath'))));
    folder = tempname();
    mkdir(folder);
    cleanup = onCleanup(@() rmdir(folder, 's'));
    saved_path = path();
    restore = onCleanup(@() path(saved_path));
    addpath(fullfile(root, 'matlab', 'pkg'));
    archive = build_pkg(fullfile(folder, 'build'), which('ricemath_graphinvariants_mex'));
    assert(exist(archive, 'file'), 2);
    expression = ['addpath(', quote(fullfile(root, 'matlab', 'tests')), '); ', ...
                  'test_pkg(', quote(folder), ', ', quote(archive), ');'];
    command = ['XDG_CONFIG_HOME=', shell_quote(fullfile(folder, 'config')), ...
               ' octave --no-gui --no-window-system --norc --quiet --eval ', ...
               shell_quote(expression)];
    [status, output] = system(command);
    assert(status == 0, 'Isolated package test failed: %s', output);
end

function install_package(folder, archive)
    % A fresh process has no checkout binding or package settings to restore.
    pkg('prefix', fullfile(folder, 'installed'), fullfile(folder, 'arch'));
    pkg('local_list', fullfile(folder, 'packages'));
    pkg('install', '-local', archive);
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

function result = quote(value)
    % Quote a literal in the child Octave expression.
    apostrophe = char(39);
    result = [apostrophe, strrep(value, apostrophe, [apostrophe, apostrophe]), apostrophe];
end

function result = shell_quote(value)
    % Keep the child expression one shell argument.
    apostrophe = char(39);
    escaped = [apostrophe, '"', apostrophe, '"', apostrophe];
    result = [apostrophe, strrep(value, apostrophe, escaped), apostrophe];
end

%!test
%! test_pkg();
