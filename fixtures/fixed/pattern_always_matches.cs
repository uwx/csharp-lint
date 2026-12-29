// rules: PatternAlwaysMatches
class BaseAlways { }
class DerivedAlways : BaseAlways { }
class PatternAlwaysMatches
{
    int F(DerivedAlways d) => d is { } b ? 1 : 0;
    int G(DerivedAlways d) => d switch { { } b => 1, _ => 0 };
    int H(DerivedAlways d) => d is { } b ? 1 : 0;
    int I(BaseAlways b) => b is DerivedAlways d ? 1 : 0;
}
