function test_errors()
    % Check both public error forms for the error kinds in the fixtures.
    % Copyright (c) 2026 Kevin J. Rice
    g = ricemath.graphinvariants.graph_empty(0);
    cases = {{'labeled_graph_count', {17}, int32(257), 'invalid_input', 'n'}, ...
             {'diameter', {g}, int32(2), 'no_value', ''}, ...
             {'adjacency_spectrum', {ricemath.graphinvariants.graph_path(2), 1}, ...
              int32(513), 'invalid_input', 'out'}};
    for k = 1:numel(cases)
        item = cases{k};
        name = ['ricemath.graphinvariants.', item{1}];
        args = item{2};
        [result, detail] = feval(name, args{:});
        assert(isempty(result));
        assert(detail.status, item{3});
        assert(detail.code, item{3});
        assert(detail.set, 0);
        assert(detail.kind_name, item{4});
        assert(detail.field, item{5});
        assert(ischar(detail.reason));
        assert(~isempty(detail.reason));
        if strcmp(item{4}, 'invalid_input')
            message = ['invalid input ', item{5}, ': ', detail.reason];
        else
            message = ['no value: ', detail.reason];
        end
        assert(detail.message, message);
        for field = {'expected', 'found', 'index', 'expected_value', 'found_value'}
            assert(~isfield(detail, field{1}));
        end
        caught = false;
        try
            result = feval(name, args{:});
        catch err
            caught = true;
            assert(err.identifier, ['ricemath:graphinvariants:', item{4}]);
            assert(err.message, message);
        end
        assert(caught);
    end
    [result, detail] = ricemath.graphinvariants.labeled_graph_count(0);
    assert(isstruct(result));
    assert(isempty(detail));
    [result, detail] = ricemath.graphinvariants.labeled_graph_count([0, 17]);
    assert(isempty(result));
    assert(detail.status, int32(257));
    [result, detail] = ricemath.graphinvariants.graph_from_edges(2, [0, 0]);
    assert(isempty(result));
    assert(detail.field, 'edges');
    % A failed vector call must discard partial output and leave no stale detail.
    [result, detail] = ricemath.graphinvariants.labeled_graph_count([17, 0]);
    assert(isempty(result));
    assert(detail.status, int32(257));
    [result, detail] = ricemath.graphinvariants.graph_path(2);
    assert(result.n, uint32(2));
    assert(isempty(detail));
    [result, detail] = ricemath.graphinvariants.version();
    assert(ischar(result));
    assert(isempty(detail));
end

%!test
%! test_errors();
