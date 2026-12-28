// rules: CS3000 CS3001 CS3002 CS3003 CS3005 CS3006 CS3007 CS3008 CS3009 CS3010 CS3011 CS3012 CS3014 CS3015 CS3016 CS3017 CS3018 CS3019 CS3021 CS3022 CS3023 CS3024 CS3026 CS3027
using System;
[assembly: CLSCompliant(true)]
[module: CLSCompliant(false)] //~ CS3017
namespace c6;
public static class Prog { public static void Main() { } }
public class A { public uint X; } //~ CS3003
