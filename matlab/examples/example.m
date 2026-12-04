% Typical graph invariants and the two-output error form.
% Copyright (c) 2026 Kevin J. Rice
g = ricemath.graphinvariants.graph_cycle(4);
trees = ricemath.graphinvariants.spanning_tree_count(g);
fprintf('spanning_tree_count: %.12g\n', double(trees.lo));
fprintf('chromatic_number: %.12g\n', double(ricemath.graphinvariants.chromatic_number(g)));
fprintf('diameter: %.12g\n', double(ricemath.graphinvariants.diameter(g)));
count = ricemath.graphinvariants.labeled_tree_count(10);
fprintf('labeled_tree_count(10): %.12g\n', double(count.lo));
[result, detail] = ricemath.graphinvariants.diameter(ricemath.graphinvariants.graph_empty(0));
fprintf('diameter(empty): %.12g %s %s\n', double(detail.code), ...
        detail.kind_name, detail.reason);
