function test_pkg(folder, archive)
    % Install in isolation so a checkout binding cannot satisfy the package call.
    % Copyright (c) 2026 Kevin J. Rice
    if nargin == 2
        install_package(folder, archive);
        return
    end
    root = fileparts(fileparts(fileparts(mfilename('fullpath'))));
    folder = tempname();
    if strncmp(folder, [root, filesep], numel(root) + 1)
        % The gate sets a checkout-local TMPDIR; the builder rejects output there.
        folder = tempname('/tmp', 'ricemath_pkg_');
    end
    assert(~strncmp(folder, [root, filesep], numel(root) + 1), ...
           'Output must be outside the checkout');
    mkdir(folder);
    cleanup = onCleanup(@() rmdir(folder, 's'));
    saved_path = path();
    restore = onCleanup(@() path(saved_path));
    addpath(fullfile(root, 'matlab', 'pkg'));
    mex_file = which('ricemath_graphinvariants_mex');
    for output_dir = {root, fullfile(root, 'unstaged', '..', 'package'), fullfile(root, 'tmp', 'x')}
        rejected = false;
        try
            build_pkg(output_dir{1}, mex_file);
        catch err
            rejected = true;
            assert(~isempty(strfind(err.message, 'outside the checkout')));
        end
        assert(rejected, 'Builder must reject output inside the checkout');
    end
    archive = build_pkg(fullfile(folder, 'build'), mex_file);
    contents = dir(fullfile(folder, 'build'));
    assert(sort({contents.name}), {'.', '..', 'ricemath-graphinvariants-0.1.0.tar.gz'});
    unpacked = fullfile(folder, 'unpacked');
    mkdir(unpacked);
    [status, output] = system(['tar -xzf ', shell_quote(archive), ...
                               ' -C ', shell_quote(unpacked)]);
    assert(status == 0, 'Cannot inspect package: %s', output);
    staged = dir(fullfile(unpacked, 'ricemath-graphinvariants-*'));
    package = fullfile(unpacked, staged(1).name);
    for license = {'LICENSE-MIT', 'LICENSE-APACHE'}
        assert(fileread(fullfile(package, license{1})), ...
               fileread(fullfile(root, license{1})));
    end
    description = fileread(fullfile(package, 'DESCRIPTION'));
    copyright = regexp(fileread(fullfile(root, 'LICENSE-MIT')), ...
                       'Copyright[^\n]+', 'match', 'once');
    assert(~isempty(strfind(description, ['Author: ', copyright])));
    assert(~isempty(strfind(description, ['Maintainer: ', copyright])));
    assert(~isempty(strfind(description, 'License: MIT OR Apache-2.0')));
    assert(~isempty(strfind(description, 'Depends: octave (>= 8.0.0)')));
    index = fileread(fullfile(package, 'INDEX'));
    for name = ricemath_graphinvariants_mex('functions')
        assert(~isempty(strfind(index, [' ricemath.graphinvariants.', name{1}, char(10)])));
    end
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
