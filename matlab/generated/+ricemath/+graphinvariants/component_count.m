function out = component_count(varargin)
% COMPONENT_COUNT Call the C component_count export.
% Usage: out = ricemath.graphinvariants.component_count(inputs).
% Inputs: real integer counts (unitless), or C graph structs; broadcast arrays.
% Output: exact integer or struct with C field names; input shape is kept.
% Errors: ricemath:graphinvariants:<kind>, with C error detail text.
% Copyright (c) 2026 Kevin J. Rice
    out = ricemath_graphinvariants_call('component_count', varargin{:});
end
