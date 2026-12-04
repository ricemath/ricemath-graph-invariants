function varargout = graph_from_edges(varargin)
% GRAPH_FROM_EDGES Call the C graph_from_edges export.
% Usage: out = ricemath.graphinvariants.graph_from_edges(n, edges).
% Inputs: scalar n and a real endpoint vector [u0 v0 u1 v1 ...], including empty.
% Output: one C graph struct; endpoints use zero-based vertex labels.
% Errors: ricemath:graphinvariants:<kind>, with C error detail text.
% Copyright (c) 2026 Kevin J. Rice
    [varargout{1:nargout}] = ricemath_graphinvariants_call('graph_from_edges', varargin{:});
end
