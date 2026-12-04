function varargout = normalized_laplacian_spectrum(varargin)
% NORMALIZED_LAPLACIAN_SPECTRUM Call the C normalized_laplacian_spectrum export.
% Usage: out = ricemath.graphinvariants.normalized_laplacian_spectrum(g).
% Inputs: one C graph struct, optional out_len; output: ascending n eigenvalues.
% [out, err] returns C status/detail instead of throwing; err is empty on success.
% One output throws ricemath:graphinvariants:<kind> with Rust Display text.
% Copyright (c) 2026 Kevin J. Rice
    [varargout{1:nargout}] = ricemath_graphinvariants_call('normalized_laplacian_spectrum', varargin{:});
end
