function varargout = walk_count(varargin)
% WALK_COUNT Call the C walk_count export.
% Usage: out = ricemath.graphinvariants.walk_count(g, k).
% Inputs: real integer counts (unitless), or C graph structs; broadcast arrays.
% Output: exact integer or struct with C field names; input shape is kept.
% Errors: ricemath:graphinvariants:<kind>, with C error detail text.
% Copyright (c) 2026 Kevin J. Rice
    [varargout{1:nargout}] = ricemath_graphinvariants_call('walk_count', varargin{:});
end
