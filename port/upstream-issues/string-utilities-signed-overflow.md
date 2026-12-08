# String numeric helpers can overflow before returning

Pin: `4cf939778df04d2b747bb2c4714fc5014a7565c7`.

Locations: common/string_utils.cpp StrNumCmp:933:940, GetTrailingInt:1447:1468, ExpandStackedPinNotation:1959:2039. Triggers: matching prefix a0/a2147483600 reaches nb*10+character before subtraction; ten trailing zeroes still overflow the final base*=10; a LONG_MAX singleton pin range overflows its loop increment. Source expressions confirm the undefined domains; adapter controls refuse before calling them. Defined-domain adjacent cases still run genuine C++ and compare exactly. No undefined native output is counted as successful parity.

Local reference-defect record only; nothing submitted upstream.
