function varargout = graph_empty(varargin)
% GRAPH_EMPTY Call the C graph_empty export.
% Usage: out = ricemath.graphinvariants.graph_empty(n).
% Inputs: real integer counts (unitless), or C graph structs; broadcast arrays.
% Output: exact integer or struct with C field names; input shape is kept.
% Errors: ricemath:graphinvariants:<kind>, with C error detail text.
% Copyright (c) 2026 Kevin J. Rice
    [varargout{1:nargout}] = ricemath_graphinvariants_call('graph_empty', varargin{:});
end
