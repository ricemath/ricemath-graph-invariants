function varargout = hyper_wiener_index(varargin)
% HYPER_WIENER_INDEX Call the C hyper_wiener_index export.
% Usage: out = ricemath.graphinvariants.hyper_wiener_index(g).
% Inputs: real integer counts (unitless), or C graph structs; broadcast arrays.
% Output: exact integer or struct with C field names; input shape is kept.
% [out, err] returns C status/detail instead of throwing; err is empty on success.
% One output throws ricemath:graphinvariants:<kind> with Rust Display text.
% Copyright (c) 2026 Kevin J. Rice
    [varargout{1:nargout}] = ricemath_graphinvariants_call('hyper_wiener_index', varargin{:});
end
