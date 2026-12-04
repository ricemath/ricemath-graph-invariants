function out = unlabeled_graph_count(varargin)
% UNLABELED_GRAPH_COUNT Call the C unlabeled_graph_count export.
% Usage: out = ricemath.graphinvariants.unlabeled_graph_count(inputs).
% Inputs: real integer counts (unitless), or C graph structs; broadcast arrays.
% Output: exact integer or struct with C field names; input shape is kept.
% Errors: ricemath:graphinvariants:<kind>, with C error detail text.
% Copyright (c) 2026 Kevin J. Rice
    out = ricemath_graphinvariants_call('unlabeled_graph_count', varargin{:});
end
