function test_docs()
    % Keep the documented script, output and API names equal to the binding.
    % Copyright (c) 2026 Kevin J. Rice
    root = fileparts(fileparts(fileparts(mfilename('fullpath'))));
    document = fileread(fullfile(root, 'docs', 'matlab.md'));
    script = fullfile(root, 'matlab', 'examples', 'example.m');
    block = regexp(document, '```matlab\n([\s\S]*?)```', 'tokens');
    source = fileread(script);
    assert(any(cellfun(@(item) strcmp(item{1}, source), block)), ...
           'Document MATLAB block differs from matlab/examples/example.m');
    output = evalc(source);
    compare_output(document, output);
    [status, names] = system('python3 -I tools/matlab/gen_mex.py --list');
    assert(status, 0);
    for name = strsplit(strtrim(names), '\n')
        assert(~isempty(strfind(document, ['`rm_graphinv_', name{1}, '`'])), ...
               'Document misses C export %s', name{1});
        assert(~isempty(strfind(document, ['ricemath.graphinvariants.', name{1}, '('])), ...
               'Document misses MATLAB call %s', name{1});
    end
    % Run every example block of the page and compare it with the block after it.
    pattern = ['```matlab\n([^`]*)```\s*(?:<!--[^>]*-->\s*)?', ...
               '```text\n([^`]*)```'];
    pairs = regexp(document, pattern, 'tokens');
    assert(numel(pairs) > 50, 'Document has too few example pairs');
    for k = 1:numel(pairs)
        actual = run_block(pairs{k}{1});
        assert(strcmp(strtrim(actual), strtrim(pairs{k}{2})), ...
               'Example %d: expected "%s", got "%s"', k, strtrim(pairs{k}{2}), strtrim(actual));
    end
    marker = '<!-- expected output of matlab/examples/example.m -->';
    start = strfind(document, marker);
    changed = [document(1:start - 1), strrep(document(start:end), ...
                                             'spanning_tree_count:', 'changed_tree_count:')];
    caught = false;
    try
        compare_output(changed, output);
    catch err
        caught = true;
        assert(~isempty(strfind(err.message, 'output line 1')));
    end
    assert(caught, 'A changed output line must fail');
end

function output = run_block(code)
    % Run one example block in its own workspace and return what it prints.
    output = evalc(code);
end

function compare_output(document, output)
    % Report the first differing output line so document changes are actionable.
    pattern = ['<!-- expected output of matlab/examples/example.m -->\s*', ...
               '```text\n([\s\S]*?)```'];
    block = regexp(document, pattern, 'tokens', 'once');
    assert(~isempty(block), 'Missing example output block');
    expected = strsplit(block{1}, '\n', 'collapsedelimiters', false);
    actual = strsplit(output, '\n', 'collapsedelimiters', false);
    for k = 1:max(numel(expected), numel(actual))
        assert(k <= numel(expected) && k <= numel(actual), ...
               'Example output line %d: line count differs', k);
        assert(strcmp(expected{k}, actual{k}), ...
               'Example output line %d: expected "%s", got "%s"', ...
               k, expected{k}, actual{k});
    end
end

%!test
%! test_docs();
