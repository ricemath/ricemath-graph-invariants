function varargout = error_kind_name(varargin)
% ERROR_KIND_NAME Call the C error_kind_name export.
% Usage: out = ricemath.graphinvariants.error_kind_name(code).
% Input: signed int32 status code; output: low-byte kind or its name.
% [out, err] returns C status/detail instead of throwing; err is empty on success.
% One output throws ricemath:graphinvariants:<kind> with Rust Display text.
% Copyright (c) 2026 Kevin J. Rice
    [varargout{1:nargout}] = ricemath_graphinvariants_call('error_kind_name', varargin{:});
end
