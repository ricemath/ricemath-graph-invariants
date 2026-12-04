function varargout = independent_domination_number_f32(varargin)
% INDEPENDENT_DOMINATION_NUMBER_F32 Call the C independent_domination_number_f32 export.
% Usage: out = ricemath.graphinvariants.independent_domination_number_f32(g).
% Inputs: real integer counts (unitless), or C graph structs; broadcast arrays.
% Output: exact integer or struct with C field names; input shape is kept.
% [out, err] returns C status/detail instead of throwing; err is empty on success.
% One output throws ricemath:graphinvariants:<kind> with Rust Display text.
% Copyright (c) 2026 Kevin J. Rice
    [varargout{1:nargout}] = ricemath_graphinvariants_call('independent_domination_number_f32', varargin{:});
end
