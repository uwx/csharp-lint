// rules: ConditionIsAlwaysTrueOrFalse ConditionIsAlwaysTrueOrFalseAccordingToNullableAPIContract
#nullable enable
using System;
using System.Collections.Generic;
using System.Linq;
namespace cv;
public enum Color { Red, Green }
public class C
{
    private string? _name;
    private readonly string _id = "x";
    public static void Use(object? o) => Console.WriteLine(o);
    public void Incr() { int i = 0; i++; if (i == 1) Use(1); i += 2; if (i > 5) Use(2); } //~ ConditionIsAlwaysTrueOrFalse
    public void Mul() { int i = 3; int j = i * 2; if (j == 6) Use(1); } //~ ConditionIsAlwaysTrueOrFalse
    public void Loop(int[] a) { int c = 0; foreach (var x in a) { if (x > 0) c++; } if (c < 0) Use(1); if (c == 0) Use(2); }
    public void For(int n) { for (int i = 0; i < n; i++) { if (i < 0) Use(1); if (i >= n) Use(2); if (n <= 0) Use(3); } }
    public void Deref(string? s) { Use(s!.Length); if (s != null) Use(1); } //~ ConditionIsAlwaysTrueOrFalse
    public void Guard(string s) { if (s == null) { return; } if (s != null) Use(1); } //~ ConditionIsAlwaysTrueOrFalse ConditionIsAlwaysTrueOrFalseAccordingToNullableAPIContract
    public void As(object o) { var s = o as string; if (s == null) return; if (s is not null) Use(s); } //~ ConditionIsAlwaysTrueOrFalse
    public void Try() { bool ok = false; try { Use(1); ok = true; } finally { if (!ok) Use(2); } }
    public void Try2() { string? s = null; try { s = Console.ReadLine(); } catch (Exception) { if (s == null) Use(1); } }
    public void Sw(int k) { switch (k) { case 1: if (k == 1) Use(1); break; case 2: Use(2); break; default: if (k == 2) Use(3); break; } } //~ ConditionIsAlwaysTrueOrFalse
    public void Enum(Color c) { if (c == Color.Red) return; if (c == Color.Red) Use(1); } //~ ConditionIsAlwaysTrueOrFalse
    public void Nullable(int? q) { if (q == null) return; if (q.HasValue) Use(1); if (q != null) Use(2); } //~ ConditionIsAlwaysTrueOrFalse
    public void Nullable2(int? q) { if (q.HasValue) { if (q == null) Use(1); } } //~ ConditionIsAlwaysTrueOrFalse
    public void Char(char c) { if (c >= 'a' && c <= 'z' && c == 'A') Use(1); }
    public void Dbl(double d) { if (d > 5 && d < 3) Use(1); double e = 1.0; if (e == 1.0) Use(2); }
    public void Str() { var s = "a"; if (s == "a") Use(1); if (s == "b") Use(2); }
    public void New() { var c = new C(); if (c != null) Use(1); if (c == null) Use(2); } //~ ConditionIsAlwaysTrueOrFalse
    public void Coal(string? s) { var t = s ?? ""; if (t == null) Use(1); } //~ ConditionIsAlwaysTrueOrFalse
    public void Two(int a, int b) { if (a < b) { if (a == b) Use(1); if (b > a) Use(2); } }
    public void Bools(bool a, bool b) { if (a) { if (a || b) Use(1); if (a && b) Use(2); Use(a); var x = a; if (x) Use(3); } }
    public bool Ret(bool a) { if (a) return a; return a; }
    public void Fld() { if (_id != null) Use(1); if (_name != null) Use(2); _name = null; if (_name == null) Use(3); } //~ ConditionIsAlwaysTrueOrFalseAccordingToNullableAPIContract
    public void List(List<int> l) { if (l.Count < 0) Use(1); if (l.Count >= 0) Use(2); if (l.FirstOrDefault() == null) Use(3); }
    public void Lam() { bool done = false; Action a = () => done = true; a(); if (done) Use(1); }
    public void Not(string s) { if (!(s is not null)) Use(1); while (s == null) { Use(2); } } //~ ConditionIsAlwaysTrueOrFalseAccordingToNullableAPIContract
    public void Dis(int x) { if (x == 1 || x == 2) { if (x == 3) Use(1); if (x != 1 && x != 2) Use(2); } } //~ ConditionIsAlwaysTrueOrFalse
    public int Tern(int x) => x > 3 ? x > 2 ? 1 : 2 : x > 5 ? 3 : 4; //~ ConditionIsAlwaysTrueOrFalse
    public void Out(string s) { if (!int.TryParse(s, out var n)) n = 5; if (n == 5) Use(1); bool r = int.TryParse(s, out n); if (r) Use(n); }
    public void Tup(int a, int b) { (a, b) = (b, a); a = 1; if (a == 1) Use(b); } //~ ConditionIsAlwaysTrueOrFalse
    public void DoW() { bool again; do { again = false; if (Console.ReadLine() == "x") again = true; } while (again); int t = 0; do { t++; } while (t < 3); if (t < 3) Use(t); } //~ ConditionIsAlwaysTrueOrFalse
    public void Obj(object o) { if (o is string) { if (o is string) Use(1); if (o is int) Use(2); if (o == null) Use(3); } } //~ ConditionIsAlwaysTrueOrFalse
    public void Pat(object o) { if (o is null) return; if (o is { }) Use(1); if (o is string { Length: > 2 } s && s != null) Use(s); } //~ ConditionIsAlwaysTrueOrFalse ConditionIsAlwaysTrueOrFalseAccordingToNullableAPIContract
    public void Bit(byte b) { int i = b; if (i > 300) Use(1); long l = i; if (l < 0) Use(2); if ((b & 3) > 5) Use(3); if (b % 4 == 7) Use(4); } //~ ConditionIsAlwaysTrueOrFalse
}
