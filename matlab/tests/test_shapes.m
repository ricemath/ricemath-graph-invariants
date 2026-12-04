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
            word_type = 'uint64';
            if strcmp(precision{1}, 'f32')
                wrapper = [name, '_f32'];
                word_type = 'uint64';
            end
            pattern = ['(?m)^R\t', precision{1}, '\t', name, '\t[^\t]*\t', ...
                       graph_words(1:end - 1), '\t3\t([^\t]+)\t-'];
            row = regexp(text, pattern, 'tokens', 'once');
            assert(~isempty(row));
            words = strsplit(row{1}, ',');
            value = feval(['ricemath.graphinvariants.', wrapper], g);
            assert(size(value), [3, 1]);
            for j = 1:numel(words)
                if strcmp(word_type, 'uint64')
                    bits = bitor(bitshift(uint64(hex2dec(words{j}(1:8))), 32), ...
                                 uint64(hex2dec(words{j}(9:16))));
                else
                    bits = uint32(hex2dec(words{j}));
                end
                assert(typecast(double(value(j)), word_type), bits);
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
%! % This Rust function has no C export yet; changes require an explicit decision.
%! assert(strtrim(skipped), 'maximum_matching');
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
