function varargout = laplacian_spectrum(varargin)
% LAPLACIAN_SPECTRUM Call the C laplacian_spectrum export.
% Usage: out = ricemath.graphinvariants.laplacian_spectrum(g).
% Inputs: one C graph struct; output: ascending column vector of n eigenvalues.
% Errors: ricemath:graphinvariants:<kind>, with C error detail text.
% Copyright (c) 2026 Kevin J. Rice
    [varargout{1:nargout}] = ricemath_graphinvariants_call('laplacian_spectrum', varargin{:});
end
