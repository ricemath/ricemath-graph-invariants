function [out, err] = ricemath_graphinvariants_call(name, varargin)
    % Broadcast real arrays and collect the scalar MEX results in the input shape.
    % Copyright (c) 2026 Kevin J. Rice
    if any(strcmp(name, {'graph_from_edges', 'error_kind_name'})) || ...
       ~isempty(strfind(name, '_spectrum'))
        for k = 1:numel(varargin)
            if isnumeric(varargin{k})
                varargin{k} = double(varargin{k});
            end
        end
        [out, err] = ricemath_graphinvariants_mex(name, varargin{:});
        err = finish_error(err, nargout);
        return
    end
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
        try
            shape = shape + zeros(size(value));
        catch
            error('ricemath:graphinvariants:invalid_input', 'Input shapes cannot broadcast');
        end
    end
    for k = 1:numel(varargin)
        dims = size(varargin{k});
        dims(end + 1:ndims(shape)) = 1;
        varargin{k} = repmat(varargin{k}, size(shape) ./ max(dims, 1));
    end
    [out, err] = ricemath_graphinvariants_mex(name, varargin{:});
    err = finish_error(err, nargout);
    if iscell(out) && isempty(out)
        out = zeros(size(shape), 'uint64');
    elseif iscell(out)
        out = reshape([out{:}], size(shape));
    end
end

function err = finish_error(err, outputs)
    % Match the Rust Display text and leave unset detail numbers absent.
    if isempty(err)
        return
    end
    switch err.kind_name
        case 'invalid_input'
            err.message = ['invalid input ', err.field, ': ', err.reason];
        case 'no_value'
            err.message = ['no value: ', err.reason];
        otherwise
            err.message = [strrep(err.kind_name, '_', ' '), ': ', err.reason];
    end
    if outputs < 2
        error(['ricemath:graphinvariants:', err.kind_name], '%s', err.message);
    end
end
