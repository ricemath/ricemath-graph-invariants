function out = matching_number_f32(varargin)
% MATCHING_NUMBER_F32 Call the C matching_number_f32 export.
% Usage: out = ricemath.graphinvariants.matching_number_f32(g).
% Inputs: real integer counts (unitless), or C graph structs; broadcast arrays.
% Output: exact integer or struct with C field names; input shape is kept.
% Errors: ricemath:graphinvariants:<kind>, with C error detail text.
% Copyright (c) 2026 Kevin J. Rice
    out = ricemath_graphinvariants_call('matching_number_f32', varargin{:});
end
