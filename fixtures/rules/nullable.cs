// rules: CS8597 CS8600 CS8601 CS8602 CS8603 CS8604 CS8605 CS8618 CS8625 CS8629 CS8765
#nullable enable
using System;
using System.Collections.Generic;
using System.Diagnostics.CodeAnalysis;
using System.Linq;

namespace Nulls
{
    public class Node
    {
        public string Name;
        public string? Label;
        public Node? Next { get; set; }
        public Node Other { get; set; }
        public string Set { get; set; } = "";
        public required string Must { get; set; }
        public string Late = null!;
        public event EventHandler Changed;
        public Node(int a) { Name = "a"; Other = this; Changed += (_, _) => { }; }
        public Node(string b) : this(1) { }
        public Node() { } //~ CS8618
        public string? Find(string key) => null;
        public virtual string Base(string? x) => "";
    }

    public class Derived : Node
    {
        [SetsRequiredMembers] public Derived() : base(1) { }
        public override string Base(string x) => ""; //~ CS8765
    }

    public class Unset { public string A; public string B { get; } public int C; public string? D; static string S; } //~ CS8618

    public static class Flow
    {
        public static int Deref(string? s) => s.Length; //~ CS8602
        public static int Checked(string? s) { if (s == null) return 0; return s.Length; }
        public static int CheckedIs(string? s) { if (s is null) return 0; return s.Length; }
        public static int Pattern(object? o) { if (o is string t) return t.Length; return o.GetHashCode(); } //~ CS8602
        public static int Empty(string? s) { if (string.IsNullOrEmpty(s)) return s.Length; return s.Length; } //~ CS8602
        public static int And(Node? n) => n != null && n.Next != null ? n.Next.Name.Length : n.Name.Length; //~ CS8602
        public static int Or(Node? n) { if (n == null || n.Next == null) return 0; return n.Next.Name.Length; }
        public static int Property(Node n) { if (n.Next != null) return n.Next.Name.Length; return n.Next.Name.Length; } //~ CS8602
        public static int Invalidated(Node n, Node m) { if (n.Next == null) return 0; n = m; return n.Next.Name.Length; } //~ CS8602
        public static int AfterDeref(string? s) { var a = s.Length; return a + s.Length; } //~ CS8602
        public static string Return(string? s) => s; //~ CS8603
        public static string? ReturnOk(string? s) => s;
        public static string ReturnNull() { return null; } //~ CS8603
        public static string Coalesce(string? s) => s ?? "x";
        public static string CoalesceNull(string? s, string? t) => s ?? t; //~ CS8603
        public static void Assign(Node n, string? s) { n.Name = s; n.Name = null; string local = s; string l2 = null; local.ToString(); } //~ CS8600 CS8601 CS8602 CS8625
        public static void Argument(string? s) { Take(s); Take(null); TakeNull(s); Console.WriteLine(s); } //~ CS8604 CS8625
        static void Take(string s) { }
        static void TakeNull(string? s) { }
        public static int ConditionalAccess(Node? n) { if (n?.Label != null) return n.Name.Length + n.Label.Length; return n?.Name.Length ?? 0; }
        public static int Loop(Node? n) { while (n != null) { n = n.Next; } return n.Name.Length; } //~ CS8602
        public static int LoopDeref(Node n) { Node? c = n; for (int i = 0; i < 3; i++) { c = c.Next; } return 0; } //~ CS8602
        public static int ValueNull(int? v) => v.Value; //~ CS8629
        public static int ValueChecked(int? v) => v.HasValue ? v.Value : (int)v; //~ CS8629
        public static int Unbox(object? o) => (int)o; //~ CS8605
        public static int Dictionary(Dictionary<string, string> d) { if (d.TryGetValue("a", out var v)) return v.Length; return v.Length; } //~ CS8602
        public static void Linq(List<string> l) { var f = l.FirstOrDefault(); Console.WriteLine(f.Length); } //~ CS8602
        public static int Suppressed(string? s) => s!.Length;
        public static int Throws(string? s) { ArgumentNullException.ThrowIfNull(s); return s.Length; }
        public static int CoalesceThrow(string? s) { var t = s ?? throw new Exception(); return t.Length + s.Length; }
        public static int CoalesceAssign(string? s) { s ??= "a"; return s.Length; }
        public static int As(object o) { var s = o as string; return s.Length; } //~ CS8602
        public static T Generic<T>() { return default; } //~ CS8603
        public static T? GenericOk<T>() { return default; }
        public static int Try(string? s) { try { s = "a"; Take(s); } catch { return s.Length; } return s.Length; } //~ CS8602
        public static int Switch(string? s) { switch (s) { case null: return 0; default: return s.Length; } }
        public static int SwitchExpr(string? s) => s switch { null => 0, _ => s.Length };
        public static bool Guard([NotNullWhen(true)] string? s) => s != null;
        public static int Guarded(string? s) { if (Guard(s)) return s.Length; return s.Length; } //~ CS8602
        public static void Lambda(string? s) { Action a = () => Console.WriteLine(s.Length); a(); if (s == null) return; Action b = () => Console.WriteLine(s.Length); b(); } //~ CS8602
        public static void Array(string?[] a, string[] b) { Console.WriteLine(a[0].Length); b[0] = null; foreach (var x in a) Console.WriteLine(x.Length); foreach (string y in a) { } } //~ CS8600 CS8602 CS8625
        public static int Length(string? a, string b) { if (a == b) return a.Length; return 0; }
        public static int MemberAfterCall(Node n) { if (n.Next == null) return 0; n.Find("a"); return n.Next.Name.Length; }
        public static int TypeTest(object? o) { if (o is not Node { Next: { } x } n) return o.GetHashCode(); return x.Name.Length + n.Next.Name.Length; } //~ CS8602
        public static string Ternary(bool c, string? s) => c ? s : "a"; //~ CS8603
        public static List<string> Lists(List<string?> l) => l;
        public static void Delegate(Action? a) { a(); a?.Invoke(); } //~ CS8602
        public static void Element(List<string>? l) { Console.WriteLine(l[0]); foreach (var x in l) { } } //~ CS8602
        public static void ForeachNull(List<string>? l) { foreach (var x in l) { } } //~ CS8602
        public static async System.Threading.Tasks.Task<string> Async(System.Threading.Tasks.Task<string?> t) { var r = await t; Console.WriteLine(r.Length); return null; } //~ CS8602 CS8603
        public static int Reassigned(string? s) { if (s == null) s = "x"; return s.Length; }
        public static int IfElse(string? s, bool c) { if (c) s = "a"; else s = null; return s.Length; } //~ CS8602
        public static void Lock(object? o) { lock (o) { } } //~ CS8602
        public static void ThrowNull(Exception? e) { throw e; } //~ CS8597
    }
}
