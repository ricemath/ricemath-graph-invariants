function test_replay()
    % Replay every native row through a public wrapper, comparing exact words.
    % Copyright (c) 2026 Kevin J. Rice
    path = getenv('RICEMATH_GRAPH_INVARIANTS_RESULTS');
    assert(~isempty(path), 'RICEMATH_GRAPH_INVARIANTS_RESULTS must name native results');
    lines = strsplit(strtrim(fileread(path)), '\n');
    counts = [0, 0, 0];
    kinds = {'int', 'f64', 'f32'};
    seen = {};
    differences = {};
    total = 0;
    ending = [];
    for line = 1:numel(lines)
        if strncmp(lines{line}, 'END ', 4)
            assert(isempty(ending), 'Duplicate END');
            ending = str2double(lines{line}(5:end));
            continue
        end
        assert(isempty(ending), 'Row after END');
        cells = strsplit(lines{line}, '\t');
        assert(numel(cells), 8);
        assert(cells{1}, 'R');
        kind = find(strcmp(kinds, cells{2}));
        assert(numel(kind), 1);
        name = cells{3};
        if kind == 3
            name = [name, '_f32'];
        end
        try
            replay_row(name, cells);
        catch err
            differences{end + 1} = sprintf('line %d %s %s: %s', ...
                                           line, name, cells{4}, err.message);
        end
        counts(kind) = counts(kind) + 1;
        total = total + 1;
        seen{end + 1} = name;
    end
    assert(total, ending, 'Row count differs from END');
    check_coverage(unique(seen));
    fprintf('MATLAB replay: %d rows (int %d, f64 %d, f32 %d), %d differences\n', ...
            total, counts, numel(differences));
    for k = 1:min(10, numel(differences))
        fprintf('%s\n', differences{k});
    end
    assert(isempty(differences), '%d fixture replay differences', numel(differences));
end

function replay_row(name, cells)
    % Decode graph words without evaluating their large integer results as doubles.
    args = [];
    if ~strcmp(cells{5}, '-')
        args = str2double(strsplit(cells{5}, ','));
    end
    if numel(args) >= 33
        g = struct('n', uint32(args(1)), 'adjacency', uint32(args(2:33)));
        inputs = [{g}, num2cell(args(34:end))];
    else
        inputs = num2cell(args);
    end
    [result, detail] = feval(['ricemath.graphinvariants.', name], inputs{:});
    status = int32(str2double(cells{6}));
    field = cells{8};
    if strcmp(field, '-')
        field = '';
    end
    if status ~= 0
        assert(isempty(result));
        assert(detail.status, status);
        assert(detail.code, status);
        assert(detail.kind_name, ricemath.graphinvariants.error_kind_name(status));
        assert(detail.field, field);
        assert(detail.set, 0);
        assert(~isempty(detail.reason));
        return
    end
    assert(isempty(detail));
    want = zeros(1, 0, 'uint64');
    if ~strcmp(cells{7}, '-')
        text = strsplit(cells{7}, ',');
        for k = 1:numel(text)
            want(k) = bitor(bitshift(uint64(hex2dec(text{k}(1:8))), 32), ...
                            uint64(hex2dec(text{k}(9:16))));
        end
    end
    assert(pack_result(result, cells{2}), want);
end

function words = pack_result(value, kind)
    % Preserve NaN payloads, signed coefficient bits and fixed Tutte row stride.
    if ~strcmp(kind, 'int')
        words = reshape(typecast(double(value(:)), 'uint64'), 1, []);
    elseif isstruct(value) && isfield(value, 'degree')
        coefficients = value.coefficients(1:double(value.degree) + 1);
        pairs = [[coefficients.lo]; typecast([coefficients.hi], 'uint64')];
        words = [uint64(value.degree), reshape(pairs, 1, [])];
    elseif isstruct(value) && isfield(value, 'x_degree')
        coefficients = reshape(value.coefficients, 25, 25);
        coefficients = coefficients(1:double(value.y_degree) + 1, ...
                                    1:double(value.x_degree) + 1);
        words = [uint64(value.x_degree), uint64(value.y_degree), coefficients(:)'];
    elseif isstruct(value)
        words = [value.lo, typecast(value.hi, 'uint64')];
    else
        words = reshape(uint64(value), 1, []);
    end
end

function check_coverage(seen)
    % Pin exports with no native rows; adding coverage must update this assertion.
    missing = strsplit(['acyclic_orientation_count acyclic_orientation_count_f32 ', ...
                        'center center_f32 periphery periphery_f32 ', ...
                        'is_bipartite is_bipartite_f32 odd_girth odd_girth_f32 ', ...
                        'hyper_wiener_index hyper_wiener_index_f32 ', ...
                        'degree_distance degree_distance_f32 gutman_index gutman_index_f32 ', ...
                        'flow_polynomial flow_polynomial_f32 ', ...
                        'reliability_polynomial reliability_polynomial_f32 ', ...
                        'chromatic_index chromatic_index_f32 closed_walk_count ', ...
                        'domination_number domination_number_f32 ', ...
                        'domination_polynomial domination_polynomial_f32 ', ...
                        'eccentricity eccentricity_f32 ', ...
                        'edge_cover_number edge_cover_number_f32 ', ...
                        'hosoya_index hosoya_index_f32 ', ...
                        'independent_domination_number independent_domination_number_f32 ', ...
                        'labeled_bicoloured_graph_count labeled_bicoloured_graph_count_f32 ', ...
                        'matching_number matching_number_f32 ', ...
                        'vertex_cover_number vertex_cover_number_f32 ', ...
                        'distance_characteristic_polynomial error_kind error_kind_name ', ...
                        'graph_complete graph_complete_bipartite graph_cycle ', ...
                        'graph_empty graph_from_edges graph_grid graph_hypercube ', ...
                        'graph_path graph_petersen graph_star graph_wheel ', ...
                        'labeled_even_graph_count labeled_even_graph_count_f32 ', ...
                        'labeled_forest_count labeled_forest_count_f32 ', ...
                        'labeled_rooted_tree_count labeled_rooted_tree_count_f32 ', ...
                        'line_graph line_graph_f32 proper_colouring_count ', ...
                        'proper_colouring_count_f32 seidel_characteristic_polynomial ', ...
                        'signless_laplacian_characteristic_polynomial ', ...
                        'unlabeled_connected_graph_count unlabeled_connected_graph_count_f32 ', ...
                        'unlabeled_forest_count unlabeled_forest_count_f32 ', ...
                        'unlabeled_rooted_tree_count unlabeled_rooted_tree_count_f32 ', ...
                        'version walk_count']);
    bound = ricemath_graphinvariants_mex('functions');
    assert(sort(setdiff(bound, seen)), sort(missing));
    assert(isempty(setdiff(seen, bound)), 'Native rows without bindings');
end

%!test
%! test_replay();
%!test
%! saved = getenv('RICEMATH_GRAPH_INVARIANTS_RESULTS');
%! restore = onCleanup(@() setenv('RICEMATH_GRAPH_INVARIANTS_RESULTS', saved));
%! setenv('RICEMATH_GRAPH_INVARIANTS_RESULTS', '');
%! try
%!     test_replay();
%!     error('test:missing', 'Expected missing environment variable');
%! catch err
%!     assert(~isempty(strfind(err.message, 'RICEMATH_GRAPH_INVARIANTS_RESULTS')));
%! end
