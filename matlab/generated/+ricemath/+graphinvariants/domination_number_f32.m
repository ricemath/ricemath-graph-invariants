function out = domination_number_f32(varargin)
% DOMINATION_NUMBER_F32 Call the C domination_number_f32 export.
% Usage: out = ricemath.graphinvariants.domination_number_f32(g).
% Inputs: real integer counts (unitless), or C graph structs; broadcast arrays.
% Output: exact integer or struct with C field names; input shape is kept.
% Errors: ricemath:graphinvariants:<kind>, with C error detail text.
% Copyright (c) 2026 Kevin J. Rice
    out = ricemath_graphinvariants_call('domination_number_f32', varargin{:});
end
