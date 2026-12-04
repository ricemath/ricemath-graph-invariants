function test_part1()
    % Compare three modules with bits from one Rust fixture_results run.
    % Copyright (c) 2026 Kevin J. Rice
    text = fileread(getenv('RICEMATH_GRAPH_INVARIANTS_RESULTS'));
    g = ricemath.graphinvariants.graph_complete(4);
    for name = {'chromatic_number', 'triangle_count', 'spanning_tree_count'}
        pattern = ['(?m)^R\tint\t', name{1}, '\t[^\t]*\t4,6,[^\t]*\t0\t([^\t]+)\t-'];
        row = regexp(text, pattern, 'tokens', 'once');
        assert(~isempty(row));
        words = strsplit(row{1}, ',');
        value = ricemath_graphinvariants_call(name{1}, g);
        if isstruct(value)
            value = [value.lo, value.hi];
        end
        assert(numel(value), numel(words));
        for k = 1:numel(words)
            bits = bitor(bitshift(uint64(hex2dec(words{k}(1:8))), 32), ...
                         uint64(hex2dec(words{k}(9:16))));
            assert(typecast(value(k), 'uint64'), bits);
        end
    end
end

%!test
%! test_part1();
%!test
%! g = ricemath.graphinvariants.graph_complete_bipartite([1; 2], [2, 3, 4]);
%! assert(reshape([g.n], 2, 3), uint32([3, 4, 5; 4, 5, 6]));
%! assert(size(ricemath.graphinvariants.component_count(g)), [2, 3]);
%! assert(size(ricemath.graphinvariants.graph_path(zeros(0, 2))), [0, 2]);
%!test
%! try
%!     ricemath.graphinvariants.graph_path(-1);
%!     error('test:missing', 'Expected invalid input');
%! catch err
%!     assert(err.identifier, 'ricemath:graphinvariants:invalid_input');
%! end
%!test
%! text = fileread('Cargo.toml');
%! version = regexp(text, 'version = "([^"]+)"', 'tokens', 'once');
%! assert(ricemath.graphinvariants.version(), version{1});
%! [status, names] = system('python3 -I tools/matlab/gen_mex.py --list');
%! assert(status, 0);
%! names = strsplit(strtrim(names), '\n');
%! for k = 1:numel(names)
%!     path = fullfile('matlab/generated/+ricemath/+graphinvariants', [names{k}, '.m']);
%!     assert(exist(path, 'file'), 2);
%! end
%!test
%! try
%!     ricemath.graphinvariants.graph_path(33);
%!     error('test:missing', 'Expected C status');
%! catch err
%!     assert(err.identifier, 'ricemath:graphinvariants:invalid_input');
%!     assert(~isempty(strfind(err.message, 'n:')));
%! end
%! g = ricemath.graphinvariants.graph_path(2);
%! p = ricemath.graphinvariants.characteristic_polynomial(g);
%! assert(p.degree, uint32(2));
%! assert(p.coefficients(1).hi, int64(-1));
%! assert(p.coefficients(3).lo, uint64(1));
%! [status, names] = system('python3 -I tools/matlab/gen_mex.py --list');
%! assert(status, 0);
%! assert(sort(ricemath_graphinvariants_mex('functions')), ...
%!        sort(strsplit(strtrim(names), '\n')));
%!test
%! % A representable uint32 reaches the core's walk-length validation.
%! g = ricemath.graphinvariants.graph_path(2);
%! try
%!     ricemath.graphinvariants.walk_count(g, intmax('uint32'));
%!     error('test:missing', 'Expected C status');
%! catch err
%!     assert(err.identifier, 'ricemath:graphinvariants:invalid_input');
%!     assert(~isempty(strfind(err.message, 'k:')));
%! end
%!test
%! % A representable uint32 reaches the core's walk-length validation.
%! g = ricemath.graphinvariants.graph_path(2);
%! try
%!     ricemath.graphinvariants.walk_count(g, intmax('uint32'));
%!     error('test:missing', 'Expected C status');
%! catch err
%!     assert(err.identifier, 'ricemath:graphinvariants:invalid_input');
%!     assert(~isempty(strfind(err.message, 'k:')));
%! end
