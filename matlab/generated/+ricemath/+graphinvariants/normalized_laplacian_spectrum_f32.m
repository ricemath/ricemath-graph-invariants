function varargout = normalized_laplacian_spectrum_f32(varargin)
% NORMALIZED_LAPLACIAN_SPECTRUM_F32 Call the C normalized_laplacian_spectrum_f32 export.
% Usage: out = ricemath.graphinvariants.normalized_laplacian_spectrum_f32(g).
% Inputs: one C graph struct; output: ascending column vector of n eigenvalues.
% Errors: ricemath:graphinvariants:<kind>, with C error detail text.
% Copyright (c) 2026 Kevin J. Rice
    [varargout{1:nargout}] = ricemath_graphinvariants_call('normalized_laplacian_spectrum_f32', varargin{:});
end
