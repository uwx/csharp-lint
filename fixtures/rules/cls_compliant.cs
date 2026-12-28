// rules: CS3000 CS3001 CS3002 CS3003 CS3005 CS3006 CS3007 CS3008 CS3009 CS3010 CS3011 CS3012 CS3014 CS3015 CS3016 CS3017 CS3018 CS3019 CS3021 CS3022 CS3023 CS3024 CS3026 CS3027
using System;
using System.Collections.Generic;
[assembly: CLSCompliant(true)]
namespace c4
{
public static class Prog { public static void Main() { } }
public class A { public uint F; public void M(uint a, sbyte b) { } public ulong R() => 0; public uint P { get; set; } public void V(params uint[] a) { } public int __x; public void _y() { } public void Va(__arglist) { } public event Func<uint>? E; internal uint I; protected uint Pr; private uint Pp; } //~ CS3000 CS3001 CS3002 CS3003 CS3008
public class B { public void Foo() { } public void foo() { } public int Bar; public int bar; public void O(int a) { } public void O(out int a) { a = 1; } public void Ar(int[] a) { } public void Ar(int[,] a) { } public void Aj(int[][] a) { } public void Aj(string[][] a) { } } //~ CS3005 CS3006 CS3007
public class b { } //~ CS3005
public class D : Nc { } [CLSCompliant(false)] public class Nc { } public interface INc { [CLSCompliant(false)] void M(); void N(uint a); } public abstract class Ab { [CLSCompliant(false)] public abstract void M(); } //~ CS3001 CS3009 CS3010 CS3011
[CLSCompliant(false)] public interface Ic { } public interface Id : Ic { } public class Ex : Ic { } //~ CS3027
public class At : Attribute { public At(int[] a) { } } public class At2 : Attribute { public At2(object[] a) { } public At2() { } } [At(new int[] { 1 })] public class Us { } //~ CS3015 CS3016
public enum Eu : uint { A } public delegate uint Dl(uint a); public class Gn<T> where T : Nc { } public class Gc : List<uint> { } public class Gd { public List<uint> L = null; public Nc N = null; public unsafe int* Pt; public UIntPtr U; public dynamic Dy; public (uint, int) T; } //~ CS3001 CS3002 CS3003 CS3009 CS3024
[CLSCompliant(true)] public class Yes { [CLSCompliant(true)] public uint Q; [CLSCompliant(false)] public uint Z; [return: CLSCompliant(true)] public int Re([CLSCompliant(false)] int a) => a; private class Pv { [CLSCompliant(true)] public int A; } [CLSCompliant(true)] private int _p; } //~ CS3003 CS3019 CS3022 CS3023
[CLSCompliant(false)] public class No { [CLSCompliant(true)] public int Q; } //~ CS3018
internal class In { [CLSCompliant(false)] public uint A; [CLSCompliant(true)] public uint B; } //~ CS3019
public class Vo { public volatile int V; public static uint operator +(Vo a, Vo b) => 1; public uint this[uint i] => i; public Vo(uint a) { } } public class lower { } public class _under { } public enum Es { _a, A, a } public class IfC { public interface __I { } } //~ CS3001 CS3002 CS3003 CS3005 CS3008 CS3026
}
namespace _ns { public class C { } } namespace C4 { public class A { } } //~ CS3005 CS3008
