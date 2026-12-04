function out = eccentricity(varargin)
% ECCENTRICITY Call the C eccentricity export.
% Usage: out = ricemath.graphinvariants.eccentricity(g, v).
% Inputs: real integer counts (unitless), or C graph structs; broadcast arrays.
% Output: exact integer or struct with C field names; input shape is kept.
% Errors: ricemath:graphinvariants:<kind>, with C error detail text.
% Copyright (c) 2026 Kevin J. Rice
    out = ricemath_graphinvariants_call('eccentricity', varargin{:});
end
