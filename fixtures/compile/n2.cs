using System.Text;
namespace n2;
public class T
{
    private static int C() => 1;
    public int UB(int n, int m, double d, long l)
    {
        m = n * 0; m = n * 1; m = 0 * n; m = 1 * n; m = n + 0; m = 0 + n; m = n - 0; m = 0 - n; m = n / 1; m = n % 1; m = n | 0; m = n & 0; m = n ^ 0; m = n * m; m = n * 2; m = n / 2; m = 0 / n; m = n * 0; m = m; m = n + n; m *= 0; m *= 1; m |= 0; m &= 0; m += 0; m -= 0; d = d + 0; d = d * 1; d = d * 0; l = l * 0; l = l * 1;
        int k = n * 0; Console.WriteLine(k); k = n * 1; Console.WriteLine(k); k = 0 + n; Console.WriteLine(k); k = n * m; Console.WriteLine(k);
        return n * 1;
    }
    public int Se(int n, string s)
    {
        return n switch { 1 => 2, 2 => 2, _ => 3 };
    }
    public int Se2(int n, string s)
    {
        return n switch { 1 => 3, 2 => 3, _ => 3 };
    }
    public int Se3(int n, string s)
    {
        return n switch { 1 => 2, _ => 2 };
    }
    public int Se4(int n, string s)
    {
        return n switch { 1 => 2, 2 => 3, _ => 2 };
    }
    public int Se5(int n, string s)
    {
        return n switch { 1 => 2, 2 => 2, _ => 2 };
    }
    public int Se6(int n, string s)
    {
        return n switch { 1 => 2, 2 => 3, 3 => 2, _ => 3 };
    }
    public int Mc(int? q, string? s, object? o, int n)
    {
        int a = q.HasValue ? q.Value : 0; int b = q != null ? q.Value : 0; int c = q == null ? 0 : q.Value; string e = s != null ? s : "x"; string f = s == null ? "x" : s; object g = o != null ? o : new object(); int h = q.HasValue ? q.Value : 5; int i = q.HasValue ? q.Value + 1 : 0; int j = q.HasValue ? 0 : q.Value;
        Console.WriteLine($"{a}{b}{c}{e}{f}{g}{h}{i}{j}");
        return 0;
    }
    public int Cn(string s, string? sn, int? q, int n)
    {
        string a = s ?? "x"; string? b = sn ?? "x"; int c = q ?? 1; string d = (s ?? "y") + "z"; int e = 0;
        return (a + b + c + d).Length + e;
    }
    public string Rb(string s, int[] a, List<int> l)
    {
        a[^0] = 1; var x = s[0..]; var y = s[..^0]; var z = s[..s.Length]; var w = s[0..^0]; var u = s[^0..]; var v = s[0..s.Length]; var t = s[1..]; var r = s[..^1]; var q = s[0..1];
        em(s[0..]); em(s[..s.Length]);
        return x + y + z + w + u + v + t + r + q;
    }
    private static void em(string s) { }
    public bool Mg(object o, string s, int n)
    {
        if (o is Bs) { } 
        if (o is string t1 && t1.Length > 0) { }
        if (o is string t2 && t2.Length > 0 && t2[0] == 'a') { }
        if (n > 1 && n < 5) { }
        if (n > 1 && n > 1) { }
        if (n == 1 || n == 2) { }
        if (n > 1 || n < 5) { }
        if (s != null && s.Length > 0) { }
        if (n > 0) { }
        return n is > 1 and < 5;
    }
    public bool Neg(object o, int n)
    {
        return !(o is Bs) || !(n == 1) || n is not > 5 || n is not (1 or 2) || !(o is string t && t.Length > 0);
    }
    public string Str(int n, string s, StringBuilder sb)
    {
        sb.Append(s + "a"); sb.Append("a" + s); sb.Append(n + "a"); sb.Append("a" + n); sb.Append(s + n); sb.Append(s + 1); sb.Append("x" + 'c'); sb.Append('c' + "x"); sb.Append('a' + 'b'); sb.Append(1 + 2);
        sb.Append(s.Length.ToString()); sb.Append(n.ToString()); sb.Append(s.ToString()); sb.Append(sb.ToString());
        string a = s + 1; string b = $"{n}"; string c = $"{s}"; string d = $"{n}{s}"; string e = $"{n.ToString()}"; string f = $"{n:N2}"; string g = $"{s.Length}"; string h = $"{C()}"; string i = $"{n + 1}";
        string j = string.Format("{0}", n); string k = string.Format("{0} {1}", n, s); string l = string.Format("{0}", s);
        Console.WriteLine(a + b + c + d + e + f + g + h + i + j + k + l);
        return "";
    }
}
public class Bs { }
