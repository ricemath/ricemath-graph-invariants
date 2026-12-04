function varargout = chromatic_index_f32(varargin)
% CHROMATIC_INDEX_F32 Call the C chromatic_index_f32 export.
% Usage: out = ricemath.graphinvariants.chromatic_index_f32(g).
% Inputs: real integer counts (unitless), or C graph structs; broadcast arrays.
% Output: exact integer or struct with C field names; input shape is kept.
% Errors: ricemath:graphinvariants:<kind>, with C error detail text.
% Copyright (c) 2026 Kevin J. Rice
    [varargout{1:nargout}] = ricemath_graphinvariants_call('chromatic_index_f32', varargin{:});
end
