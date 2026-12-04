function varargout = signless_laplacian_spectrum(varargin)
% SIGNLESS_LAPLACIAN_SPECTRUM Call the C signless_laplacian_spectrum export.
% Usage: out = ricemath.graphinvariants.signless_laplacian_spectrum(g).
% Inputs: one C graph struct; output: ascending column vector of n eigenvalues.
% Errors: ricemath:graphinvariants:<kind>, with C error detail text.
% Copyright (c) 2026 Kevin J. Rice
    [varargout{1:nargout}] = ricemath_graphinvariants_call('signless_laplacian_spectrum', varargin{:});
end
