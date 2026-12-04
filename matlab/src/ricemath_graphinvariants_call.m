function out = ricemath_graphinvariants_call(name, varargin)
    % Broadcast real arrays and collect the scalar MEX results in the input shape.
    % Copyright (c) 2026 Kevin J. Rice
    shape = 0;
    for k = 1:numel(varargin)
        value = varargin{k};
        if isnumeric(value)
            if ~isreal(value) || issparse(value)
                error('ricemath:graphinvariants:invalid_input', 'Expected full real input');
            end
            varargin{k} = double(value);
        elseif ~isstruct(value)
            error('ricemath:graphinvariants:invalid_input', 'Expected numeric or graph input');
        end
        shape = shape + zeros(size(value));
    end
    for k = 1:numel(varargin)
        dims = size(varargin{k});
        dims(end + 1:ndims(shape)) = 1;
        varargin{k} = repmat(varargin{k}, size(shape) ./ dims);
    end
    out = ricemath_graphinvariants_mex(name, varargin{:});
    if iscell(out)
        if isempty(out)
            out = zeros(size(shape), 'uint64');
        else
            out = reshape([out{:}], size(shape));
        end
    end
end
