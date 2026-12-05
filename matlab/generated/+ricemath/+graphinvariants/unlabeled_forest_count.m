function varargout = unlabeled_forest_count(varargin)
% UNLABELED_FOREST_COUNT Call the C unlabeled_forest_count export.
% Usage: out = ricemath.graphinvariants.unlabeled_forest_count(n).
% Inputs: real integer counts (unitless), or C graph structs; broadcast arrays.
% Output: exact integer or struct with C field names; input shape is kept.
% [out, err] returns C status/detail instead of throwing; err is empty on success.
% One output throws ricemath:graphinvariants:<kind> with Rust Display text.
% Copyright (c) 2026 Kevin J. Rice
    [varargout{1:nargout}] = ricemath_graphinvariants_call('unlabeled_forest_count', varargin{:});
end
