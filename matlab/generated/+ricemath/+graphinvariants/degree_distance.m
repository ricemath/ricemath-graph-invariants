function varargout = degree_distance(varargin)
% DEGREE_DISTANCE Call the C degree_distance export.
% Usage: out = ricemath.graphinvariants.degree_distance(g).
% Inputs: real integer counts (unitless), or C graph structs; broadcast arrays.
% Output: exact integer or struct with C field names; input shape is kept.
% [out, err] returns C status/detail instead of throwing; err is empty on success.
% One output throws ricemath:graphinvariants:<kind> with Rust Display text.
% Copyright (c) 2026 Kevin J. Rice
    [varargout{1:nargout}] = ricemath_graphinvariants_call('degree_distance', varargin{:});
end
