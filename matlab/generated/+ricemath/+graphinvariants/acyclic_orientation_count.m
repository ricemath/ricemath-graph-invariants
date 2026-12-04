function varargout = acyclic_orientation_count(varargin)
% ACYCLIC_ORIENTATION_COUNT Call the C acyclic_orientation_count export.
% Usage: out = ricemath.graphinvariants.acyclic_orientation_count(g).
% Inputs: real integer counts (unitless), or C graph structs; broadcast arrays.
% Output: exact integer or struct with C field names; input shape is kept.
% Errors: ricemath:graphinvariants:<kind>, with C error detail text.
% Copyright (c) 2026 Kevin J. Rice
    [varargout{1:nargout}] = ricemath_graphinvariants_call('acyclic_orientation_count', varargin{:});
end
