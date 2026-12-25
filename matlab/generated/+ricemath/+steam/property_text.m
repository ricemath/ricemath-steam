function varargout = property_text(value1, value2)
%PROPERTY_TEXT IF97 steam function property_text (C export rm_steam_property_text).
%   r = ricemath.steam.property_text(value1, value2)
%
%   Inputs (real double or single arrays; scalars broadcast; single gives single):
%     value1  first input value, in the unit of its input code
%     value2  second input value, in the unit of its input code
%
%   Output r: value, the input shape.
%
%   Errors: ricemath:steam:<kind> with kind one of invalid_input, out_of_range, no_value, null_pointer, panic, unknown_error.
%
% Copyright (c) 2026 Kevin J. Rice
    [varargout{1:nargout}] = ricemath_steam_call('property_text', value1, value2);
end
