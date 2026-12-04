function test_part1()
    % Verify scalar calls, broadcasting, errors, version and generated coverage.
    % Copyright (c) 2026 Kevin J. Rice
end

%!test
%! g = ricemath.graphinvariants.graph_complete(4);
%! % Exact uint64 output bits from the Rust fixture_results example run.
%! assert(typecast(ricemath.graphinvariants.chromatic_number(g), 'uint64'), uint64(4));
%! assert(typecast(ricemath.graphinvariants.triangle_count(g), 'uint64'), uint64(4));
%! t = ricemath.graphinvariants.spanning_tree_count(g);
%! assert(typecast(t.lo, 'uint64'), uint64(16));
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
