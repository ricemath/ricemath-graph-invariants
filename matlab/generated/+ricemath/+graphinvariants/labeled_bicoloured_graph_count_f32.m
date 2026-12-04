function out = labeled_bicoloured_graph_count_f32(varargin)
% LABELED_BICOLOURED_GRAPH_COUNT_F32 Call the C labeled_bicoloured_graph_count_f32 export.
% Usage: out = ricemath.graphinvariants.labeled_bicoloured_graph_count_f32(n).
% Inputs: real integer counts (unitless), or C graph structs; broadcast arrays.
% Output: exact integer or struct with C field names; input shape is kept.
% Errors: ricemath:graphinvariants:<kind>, with C error detail text.
% Copyright (c) 2026 Kevin J. Rice
    out = ricemath_graphinvariants_call('labeled_bicoloured_graph_count_f32', varargin{:});
end
