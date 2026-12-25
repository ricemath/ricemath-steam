function varargout = property(output, input1, value1, input2, value2)
%PROPERTY IF97 steam function property (C export rm_steam_property).
%   r = ricemath.steam.property(output, input1, value1, input2, value2)
%
%   Inputs (real double or single arrays; scalars broadcast; single gives single):
%     output  property code of the result (integer, 0 T, 1 P, 2 h, 3 s, 4 v, 5 rho, 6 u, 7 cp, 8 cv, 9 w, 10 x, 11 mu, 12 lambda, 13 sigma, 14 Pr)
%     input1  property code of the first input (integer, same codes)
%     value1  first input value, in the unit of its input code
%     input2  property code of the second input (integer, same codes)
%     value2  second input value, in the unit of its input code
%
%   Output r: value, the input shape.
%
%   Errors: ricemath:steam:<kind> with kind one of invalid_input, out_of_range, no_value, null_pointer, panic, unknown_error.
%
% Copyright (c) 2026 Kevin J. Rice
    [varargout{1:nargout}] = ricemath_steam_call('property', output, input1, value1, input2, value2);
end
