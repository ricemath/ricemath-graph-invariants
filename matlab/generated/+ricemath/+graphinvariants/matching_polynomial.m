function out = matching_polynomial(varargin)
% MATCHING_POLYNOMIAL Call the C matching_polynomial export.
% Usage: out = ricemath.graphinvariants.matching_polynomial(inputs).
% Inputs: real integer counts (unitless), or C graph structs; broadcast arrays.
% Output: exact integer or struct with C field names; input shape is kept.
% Errors: ricemath:graphinvariants:<kind>, with C error detail text.
% Copyright (c) 2026 Kevin J. Rice
    out = ricemath_graphinvariants_call('matching_polynomial', varargin{:});
end
