function test_shapes()
    % Check column spectra against bits from one Rust fixture_results run.
    % Copyright (c) 2026 Kevin J. Rice
    text = fileread(getenv('RICEMATH_GRAPH_INVARIANTS_RESULTS'));
    g = ricemath.graphinvariants.graph_path(3);
    graph_words = sprintf('%u,', [g.n, g.adjacency]);
    names = {'adjacency_spectrum', 'laplacian_spectrum', ...
             'signless_laplacian_spectrum', 'normalized_laplacian_spectrum'};
    for precision = {'f64', 'f32'}
        for k = 1:numel(names)
            name = names{k};
            wrapper = name;
            if strcmp(precision{1}, 'f32')
                wrapper = [name, '_f32'];
            end
            pattern = ['(?m)^R\t', precision{1}, '\t', name, '\t[^\t]*\t', ...
                       graph_words, '3\t0\t([^\t]+)\t-'];
            row = regexp(text, pattern, 'tokens', 'once');
            assert(~isempty(row));
            words = strsplit(row{1}, ',');
            value = feval(['ricemath.graphinvariants.', wrapper], g);
            assert(size(value), [3, 1]);
            for j = 1:numel(words)
                bits = bitor(bitshift(uint64(hex2dec(words{j}(1:8))), 32), ...
                             uint64(hex2dec(words{j}(9:16))));
                assert(typecast(double(value(j)), 'uint64'), bits);
            end
            assert(strcmp(class(value), 'single'), strcmp(precision{1}, 'f32'));
            try
                feval(['ricemath.graphinvariants.', wrapper], [g, g]);
                error('test:missing', 'Expected one graph');
            catch err
                assert(err.identifier, 'ricemath:graphinvariants:invalid_input');
            end
            empty = feval(['ricemath.graphinvariants.', wrapper], ...
                          ricemath.graphinvariants.graph_empty(0));
            assert(size(empty), [0, 1]);
        end
    end
end

%!test
%! test_shapes();
%!test
%! [status, skipped] = system('python3 -I tools/matlab/gen_mex.py --list-skipped');
%! assert(status, 0);
%! % Matching buffer adapters remain for the MATLAB binding row.
%! assert(strtrim(skipped), sprintf('maximum_matching\nmaximum_matching_f32'));
%!test
%! g = ricemath.graphinvariants.graph_from_edges(3, [0, 1, 1, 2]);
%! assert(g, ricemath.graphinvariants.graph_path(3));
%! assert(ricemath.graphinvariants.graph_from_edges(3, [0; 1; 1; 2]), g);
%! assert(ricemath.graphinvariants.graph_from_edges(0, []), ...
%!        ricemath.graphinvariants.graph_empty(0));
%! for edges = {[0, 1, 2], ones(2), [0, NaN], [0, 3], [0, 0], [0, 1, 1, 0]}
%!     try
%!         ricemath.graphinvariants.graph_from_edges(3, edges{1});
%!         error('test:missing', 'Expected invalid input');
%!     catch err
%!         assert(err.identifier, 'ricemath:graphinvariants:invalid_input');
%!     end
%! end

%!test
%! assert(ricemath.graphinvariants.error_kind([0, 257, -1]), int32([0, 1, 255]));
%! assert(ricemath.graphinvariants.error_kind_name(257), 'invalid_input');
%! assert(ricemath.graphinvariants.error_kind_name(-1), 'unknown');
%! for code = {NaN, Inf, 1.5, 2^31, -2^31 - 1, 1i}
%!     try
%!         ricemath.graphinvariants.error_kind(code{1});
%!         error('test:missing', 'Expected invalid code');
%!     catch err
%!         assert(err.identifier, 'ricemath:graphinvariants:invalid_input');
%!     end
%! end
%!test
%! text = fileread('capi/include/ricemath_graphinv.h');
%! exports = regexp(text, 'rm_graphinv_(\w+)\(', 'tokens');
%! exports = cellfun(@(value) value{1}, exports, 'UniformOutput', false);
%! [status, names] = system('python3 -I tools/matlab/gen_mex.py --list');
%! assert(status, 0);
%! [status, skipped] = system('python3 -I tools/matlab/gen_mex.py --list-skipped');
%! assert(status, 0);
%! covered = [strsplit(strtrim(names), '\n'), strsplit(strtrim(skipped), '\n')];
%! assert(sort(covered), sort(exports));
