function out = edge_cover_number_f32(varargin)
% EDGE_COVER_NUMBER_F32 Call the C edge_cover_number_f32 export.
% Usage: out = ricemath.graphinvariants.edge_cover_number_f32(g).
% Inputs: real integer counts (unitless), or C graph structs; broadcast arrays.
% Output: exact integer or struct with C field names; input shape is kept.
% Errors: ricemath:graphinvariants:<kind>, with C error detail text.
% Copyright (c) 2026 Kevin J. Rice
    out = ricemath_graphinvariants_call('edge_cover_number_f32', varargin{:});
end
