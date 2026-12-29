// rules: PatternIsAlwaysTrueOrFalse
class PatternBool
{
    bool F(bool b) => b is true; //~ PatternIsAlwaysTrueOrFalse
    bool G(bool b) => b is false; //~ PatternIsAlwaysTrueOrFalse
    bool H(bool? b) => b is true;
    bool I(bool b) => b;
}
