function out = graph_path(varargin)
% GRAPH_PATH Call the C graph_path export.
% Usage: out = ricemath.graphinvariants.graph_path(inputs).
% Inputs: real integer counts (unitless), or C graph structs; broadcast arrays.
% Output: exact integer or struct with C field names; input shape is kept.
% Errors: ricemath:graphinvariants:<kind>, with C error detail text.
% Copyright (c) 2026 Kevin J. Rice
    out = ricemath_graphinvariants_call('graph_path', varargin{:});
end
