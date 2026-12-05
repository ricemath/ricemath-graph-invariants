function varargout = graph_complete_bipartite(varargin)
% GRAPH_COMPLETE_BIPARTITE Call the C graph_complete_bipartite export.
% Usage: out = ricemath.graphinvariants.graph_complete_bipartite(a, b).
% Inputs: real integer counts (unitless), or C graph structs; broadcast arrays.
% Output: exact integer or struct with C field names; input shape is kept.
% [out, err] returns C status/detail instead of throwing; err is empty on success.
% One output throws ricemath:graphinvariants:<kind> with Rust Display text.
% Copyright (c) 2026 Kevin J. Rice
    [varargout{1:nargout}] = ricemath_graphinvariants_call('graph_complete_bipartite', varargin{:});
end
