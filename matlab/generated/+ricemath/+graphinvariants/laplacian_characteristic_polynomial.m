function varargout = laplacian_characteristic_polynomial(varargin)
% LAPLACIAN_CHARACTERISTIC_POLYNOMIAL Call the C laplacian_characteristic_polynomial export.
% Usage: out = ricemath.graphinvariants.laplacian_characteristic_polynomial(g).
% Inputs: real integer counts (unitless), or C graph structs; broadcast arrays.
% Output: exact integer or struct with C field names; input shape is kept.
% Errors: ricemath:graphinvariants:<kind>, with C error detail text.
% Copyright (c) 2026 Kevin J. Rice
    [varargout{1:nargout}] = ricemath_graphinvariants_call('laplacian_characteristic_polynomial', varargin{:});
end
