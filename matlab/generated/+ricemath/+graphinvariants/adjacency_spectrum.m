function varargout = adjacency_spectrum(varargin)
% ADJACENCY_SPECTRUM Call the C adjacency_spectrum export.
% Usage: out = ricemath.graphinvariants.adjacency_spectrum(g).
% Inputs: one C graph struct; output: ascending column vector of n eigenvalues.
% Errors: ricemath:graphinvariants:<kind>, with C error detail text.
% Copyright (c) 2026 Kevin J. Rice
    [varargout{1:nargout}] = ricemath_graphinvariants_call('adjacency_spectrum', varargin{:});
end
