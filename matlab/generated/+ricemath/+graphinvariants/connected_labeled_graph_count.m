function out = connected_labeled_graph_count(varargin)
% CONNECTED_LABELED_GRAPH_COUNT Call the C connected_labeled_graph_count export.
% Usage: out = ricemath.graphinvariants.connected_labeled_graph_count(inputs).
% Inputs: real integer counts (unitless), or C graph structs; broadcast arrays.
% Output: exact integer or struct with C field names; input shape is kept.
% Errors: ricemath:graphinvariants:<kind>, with C error detail text.
% Copyright (c) 2026 Kevin J. Rice
    out = ricemath_graphinvariants_call('connected_labeled_graph_count', varargin{:});
end
