// rules: PatternNeverMatches
class PatternNeverMatches
{
    bool F(int n, object o)
    {
        if (n is string text) return text.Length > 0; //~ PatternNeverMatches
        if (o is string s) return s.Length > 0;
        if (n is int i) return i > 0;
        return false;
    }
}
