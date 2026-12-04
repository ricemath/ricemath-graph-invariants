function varargout = graph_cycle(varargin)
% GRAPH_CYCLE Call the C graph_cycle export.
% Usage: out = ricemath.graphinvariants.graph_cycle(n).
% Inputs: real integer counts (unitless), or C graph structs; broadcast arrays.
% Output: exact integer or struct with C field names; input shape is kept.
% Errors: ricemath:graphinvariants:<kind>, with C error detail text.
% Copyright (c) 2026 Kevin J. Rice
    [varargout{1:nargout}] = ricemath_graphinvariants_call('graph_cycle', varargin{:});
end
