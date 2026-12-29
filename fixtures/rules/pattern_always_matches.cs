// rules: PatternAlwaysMatches
class BaseAlways { }
class DerivedAlways : BaseAlways { }
class PatternAlwaysMatches
{
    int F(DerivedAlways d) => d is BaseAlways b ? 1 : 0; //~ PatternAlwaysMatches
    int G(DerivedAlways d) => d switch { BaseAlways b => 1, _ => 0 }; //~ PatternAlwaysMatches
    int H(DerivedAlways d) => d is BaseAlways { } b ? 1 : 0; //~ PatternAlwaysMatches
    int I(BaseAlways b) => b is DerivedAlways d ? 1 : 0;
}
