function varargout = error_kind(varargin)
% ERROR_KIND Call the C error_kind export.
% Usage: out = ricemath.graphinvariants.error_kind(code).
% Input: signed int32 status code; output: low-byte kind or its name.
% Errors: ricemath:graphinvariants:<kind>, with C error detail text.
% Copyright (c) 2026 Kevin J. Rice
    [varargout{1:nargout}] = ricemath_graphinvariants_call('error_kind', varargin{:});
end
