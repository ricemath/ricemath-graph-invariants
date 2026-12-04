function out = hosoya_index(varargin)
% HOSOYA_INDEX Call the C hosoya_index export.
% Usage: out = ricemath.graphinvariants.hosoya_index(g).
% Inputs: real integer counts (unitless), or C graph structs; broadcast arrays.
% Output: exact integer or struct with C field names; input shape is kept.
% Errors: ricemath:graphinvariants:<kind>, with C error detail text.
% Copyright (c) 2026 Kevin J. Rice
    out = ricemath_graphinvariants_call('hosoya_index', varargin{:});
end
