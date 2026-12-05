function varargout = graph_from_edges(varargin)
% GRAPH_FROM_EDGES Call the C graph_from_edges export.
% Usage: out = ricemath.graphinvariants.graph_from_edges(n, edges).
% Inputs: scalar n and a real endpoint vector [u0 v0 u1 v1 ...], including empty.
% Output: one C graph struct; endpoints use zero-based vertex labels.
% [out, err] returns C status/detail instead of throwing; err is empty on success.
% One output throws ricemath:graphinvariants:<kind> with Rust Display text.
% Copyright (c) 2026 Kevin J. Rice
    [varargout{1:nargout}] = ricemath_graphinvariants_call('graph_from_edges', varargin{:});
end
