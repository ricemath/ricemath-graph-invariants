function varargout = signless_laplacian_spectrum_f32(varargin)
% SIGNLESS_LAPLACIAN_SPECTRUM_F32 Call the C signless_laplacian_spectrum_f32 export.
% Usage: out = ricemath.graphinvariants.signless_laplacian_spectrum_f32(g).
% Inputs: one C graph struct, optional out_len; output: ascending n eigenvalues.
% [out, err] returns C status/detail instead of throwing; err is empty on success.
% One output throws ricemath:graphinvariants:<kind> with Rust Display text.
% Copyright (c) 2026 Kevin J. Rice
    [varargout{1:nargout}] = ricemath_graphinvariants_call('signless_laplacian_spectrum_f32', varargin{:});
end
