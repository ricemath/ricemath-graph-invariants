function varargout = signless_laplacian_characteristic_polynomial(varargin)
% SIGNLESS_LAPLACIAN_CHARACTERISTIC_POLYNOMIAL Call the C signless_laplacian_characteristic_polynomial export.
% Usage: out = ricemath.graphinvariants.signless_laplacian_characteristic_polynomial(g).
% Inputs: real integer counts (unitless), or C graph structs; broadcast arrays.
% Output: exact integer or struct with C field names; input shape is kept.
% [out, err] returns C status/detail instead of throwing; err is empty on success.
% One output throws ricemath:graphinvariants:<kind> with Rust Display text.
% Copyright (c) 2026 Kevin J. Rice
    [varargout{1:nargout}] = ricemath_graphinvariants_call('signless_laplacian_characteristic_polynomial', varargin{:});
end
