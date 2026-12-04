function varargout = wiener_index(varargin)
% WIENER_INDEX Call the C wiener_index export.
% Usage: out = ricemath.graphinvariants.wiener_index(g).
% Inputs: real integer counts (unitless), or C graph structs; broadcast arrays.
% Output: exact integer or struct with C field names; input shape is kept.
% Errors: ricemath:graphinvariants:<kind>, with C error detail text.
% Copyright (c) 2026 Kevin J. Rice
    [varargout{1:nargout}] = ricemath_graphinvariants_call('wiener_index', varargin{:});
end
