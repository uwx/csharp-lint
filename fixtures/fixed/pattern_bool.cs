// rules: PatternIsAlwaysTrueOrFalse
class PatternBool
{
    bool F(bool b) => b;
    bool G(bool b) => !b;
    bool H(bool? b) => b is true;
    bool I(bool b) => b;
}
