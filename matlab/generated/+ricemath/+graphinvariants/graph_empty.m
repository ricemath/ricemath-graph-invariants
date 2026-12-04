function varargout = graph_empty(varargin)
% GRAPH_EMPTY Call the C graph_empty export.
% Usage: out = ricemath.graphinvariants.graph_empty(n).
% Inputs: real integer counts (unitless), or C graph structs; broadcast arrays.
% Output: exact integer or struct with C field names; input shape is kept.
% [out, err] returns C status/detail instead of throwing; err is empty on success.
% One output throws ricemath:graphinvariants:<kind> with Rust Display text.
% Copyright (c) 2026 Kevin J. Rice
    [varargout{1:nargout}] = ricemath_graphinvariants_call('graph_empty', varargin{:});
end
