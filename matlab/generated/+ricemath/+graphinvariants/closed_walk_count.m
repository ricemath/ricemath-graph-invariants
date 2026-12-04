function out = closed_walk_count(varargin)
% CLOSED_WALK_COUNT Call the C closed_walk_count export.
% Usage: out = ricemath.graphinvariants.closed_walk_count(inputs).
% Inputs: real integer counts (unitless), or C graph structs; broadcast arrays.
% Output: exact integer or struct with C field names; input shape is kept.
% Errors: ricemath:graphinvariants:<kind>, with C error detail text.
% Copyright (c) 2026 Kevin J. Rice
    out = ricemath_graphinvariants_call('closed_walk_count', varargin{:});
end
