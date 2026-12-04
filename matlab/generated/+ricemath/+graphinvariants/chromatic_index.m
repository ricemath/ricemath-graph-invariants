function varargout = chromatic_index(varargin)
% CHROMATIC_INDEX Call the C chromatic_index export.
% Usage: out = ricemath.graphinvariants.chromatic_index(g).
% Inputs: real integer counts (unitless), or C graph structs; broadcast arrays.
% Output: exact integer or struct with C field names; input shape is kept.
% Errors: ricemath:graphinvariants:<kind>, with C error detail text.
% Copyright (c) 2026 Kevin J. Rice
    [varargout{1:nargout}] = ricemath_graphinvariants_call('chromatic_index', varargin{:});
end
