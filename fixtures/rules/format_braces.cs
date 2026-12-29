// rules: FormatSpecifierCapturesRightBraces
using System;
class FormatBraces
{
    string A() => string.Format("{0:x}}}", 42); //~ FormatSpecifierCapturesRightBraces
    string B() => string.Format("{0:x}", 42);
    string C() => string.Format("{0} }}", 42);
    string D() => $"Value: {42:x}}}"; //~ FormatSpecifierCapturesRightBraces
    string E() => $"Value: {42:x}";
    string F() => string.Format("{0:x} }}", 42);
    string G() => string.Format("{0}}", 42);
}
