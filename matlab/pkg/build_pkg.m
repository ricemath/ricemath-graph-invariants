function archive = build_pkg(out_dir, mex_file)
    % Build a platform-specific Octave package without writing into the checkout.
    % Copyright (c) 2026 Kevin J. Rice
    root = fileparts(fileparts(fileparts(mfilename('fullpath'))));
    out_dir = destination(out_dir);
    assert(~strcmp(out_dir, root) && ...
           ~strncmp(out_dir, [root, filesep], numel(root) + 1), ...
           'Package output must be outside the checkout');
    assert(exist(mex_file, 'file') == 3 || exist(mex_file, 'file') == 2, ...
           'Expected a prebuilt MEX file');
    description = fileread(fullfile(root, 'matlab', 'pkg', 'DESCRIPTION'));
    version = regexp(description, '(?m)^Version: ([^\n]+)', 'tokens', 'once');
    manifest = fileread(fullfile(root, 'Cargo.toml'));
    core = regexp(manifest, 'version = "([^"]+)"', 'tokens', 'once');
    assert(strcmp(version{1}, core{1}), 'Package and core versions differ');
    generator = fullfile(root, 'tools', 'matlab', 'gen_mex.py');
    [status, names] = system(['python3 -I ', shell_quote(generator), ' --list']);
    assert(status == 0, 'Cannot list C exports');
    mkdir(out_dir);
    stage = tempname(out_dir);
    mkdir(stage);
    cleanup = onCleanup(@() rmdir(stage, 's'));
    name = ['ricemath-graphinvariants-', version{1}];
    package = fullfile(stage, name);
    mkdir(package);
    inst = fullfile(package, 'inst');
    copyfile(fullfile(root, 'matlab', 'src'), inst);
    copyfile(fullfile(root, 'matlab', 'generated', '+ricemath'), fullfile(inst, '+ricemath'));
    copyfile(mex_file, fullfile(inst, ['ricemath_graphinvariants_mex.', mexext()]));
    copyfile(fullfile(root, 'matlab', 'pkg', 'DESCRIPTION'), package);
    for license = {'LICENSE-MIT', 'LICENSE-APACHE'}
        copyfile(fullfile(root, license{1}), package);
    end
    copyfile(fullfile(root, 'LICENSE-MIT'), fullfile(package, 'COPYING'));
    file = fopen(fullfile(package, 'INDEX'), 'w');
    assert(file >= 0, 'Cannot write INDEX');
    close_file = onCleanup(@() fclose(file));
    fprintf(file, 'ricemath-graphinvariants >> RiceMath graph invariants\nGraph invariants\n');
    for function_name = strsplit(strtrim(names), '\n')
        fprintf(file, ' ricemath.graphinvariants.%s\n', function_name{1});
    end
    clear close_file;
    tar_file = fullfile(stage, [name, '.tar']);
    tar(tar_file, {name}, stage);
    compressed = gzip(tar_file, out_dir);
    archive = compressed{1};
end

function result = destination(value)
    % Resolve existing ancestors before checking the checkout boundary, including symlinks.
    value = make_absolute_filename(value);
    assert(~any(strcmp(strsplit(value, filesep), '..')), ...
           'Package output must be outside the checkout; parent components are unsupported');
    suffix = '';
    while ~exist(value, 'dir')
        [parent, leaf, extension] = fileparts(value);
        assert(~strcmp(parent, value), 'Cannot resolve output directory');
        suffix = fullfile([leaf, extension], suffix);
        value = parent;
    end
    result = fullfile(canonicalize_file_name(value), suffix);
end

function result = shell_quote(value)
    % Quote a path as one POSIX shell argument, including embedded apostrophes.
    result = ['''', strrep(value, '''', '''"''"'''), ''''];
end
