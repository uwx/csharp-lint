// rules: CS0067 CS0108 CS0109 CS0114 CS0162 CS0169 CS0183 CS0252 CS0253 CS0414 CS0465 CS0472 CS0612 CS0618 CS0649 CS0652 CS0659 CS0660 CS0661 CS0665 CS0672 CS0693 CS1030
using System;
using System.Threading.Tasks;

namespace Warn
{
    /// <summary>Base.</summary>
    public class Animal
    {
        /// <summary>x</summary>
        public int Legs;
        /// <summary>x</summary>
        public virtual void Speak() { }
        /// <summary>x</summary>
        public void Walk(int steps) { }
        /// <summary>x</summary>
        public virtual int Age => 1;
        /// <summary>x</summary>
        public class Food { }
        /// <summary>x</summary>
        [Obsolete("use Speak")] public void Shout() { }
        /// <summary>x</summary>
        [Obsolete] public virtual void Whisper() { }
    }

    internal class Dog : Animal
    {
        new public int Legs;
        new public void Speak() { }
        new public void Walk(int steps) { }
        public void Walk(string where) { }
        new public int Age => 2;
        public class Food { }
        public void Bark() { }
        public void Walk(long steps) { }
        [Obsolete]
        public override void Whisper() { }
        [Obsolete]
        public static void Main2() { new Dog().Legs = 1; new Dog().Shout(); new Animal().Whisper(); Console.WriteLine(new Dog().Legs); }
        [Obsolete] public static void Old() { new Dog().Shout(); }
    }

    internal class Fields
    {
        private int _never;
        private int _assigned = 3;
        private int _onlyRead;
        private int _used;
        private static string s_onlyRead;
        internal string Unset;
        private readonly int _ctor;
        private int _written;
        public event EventHandler Unused;
        public event EventHandler Raised;
        public Fields() { _ctor = 1; _written = 2; }
        public int Sum() { _used++; Raised?.Invoke(this, EventArgs.Empty); return _onlyRead + _used + (s_onlyRead + Unset).Length; }
    }

    internal class Equal
    {
        public int X;
        public override bool Equals(object o) => o is Equal e && e.X == X;

        public override int GetHashCode() { unchecked { var h = 17; h = h * 31 + X.GetHashCode(); return h; } }
    }

    internal class Operators
    {
        public static bool operator ==(Operators a, Operators b) => true;
        public static bool operator !=(Operators a, Operators b) => false;

        public override bool Equals(object obj) => obj is Operators other && this == other;

        public override int GetHashCode() => 0;
    }

    internal class Flow
    {
        public static int Unreachable(int n)
        {
            return n;
            Console.WriteLine(n);
        }
        public static void AfterLoop()
        {
            while (true) { }
            Console.WriteLine();
        }
        public static void AfterBreakable(int n)
        {
            while (true) { if (n++ > 3) break; }
            Console.WriteLine();
        }
        public static int Constant()
        {
            if (false) { Console.WriteLine("no"); }
            for (int i = 0; ; i++) { throw new Exception(); i++; }
        }
        public static int Switches(int n)
        {
            switch (n) { case 1: return 1; default: throw new Exception(); }
            return 2;
        }
        public static int Tries()
        {
            try { return 1; } finally { Console.WriteLine(); }
            return 2;
        }
        public static void Conditions(int n, bool b, string s, object o, byte y, uint u)
        {
            if (b = true) { }
            if (n == null) { }
            if (n is int) { }
            if (s is object) { }
            if (o == s) { }
            if (s == o) { }
            if (y == 300) { }
            if (u < 0) { }
            if (y >= 0) { }
            if ((bool)(b = false)) { }
            int? q = null;
            if (q == null) { }
        }
        public static async Task NoAwait() { Console.WriteLine(); }
        public static async Task<int> Awaits() { await Task.Yield(); return 1; }
    }

    internal class Outer<T>
    {
        public void M<T>(T t) { }
        public class Inner<T> { }
        public void Ok<U>(U t) { }
    }

    internal class Finals { protected virtual void Finalize() { } }

    /// <summary>x</summary>
    public class Documented
    {
        public int Missing;
        public void MissingToo() { }
        /// <summary>x</summary>
        /// <param name="a">x</param>
        /// <param name="c">x</param>
        public void Params(int a, int b) { }
        /// <summary>x</summary>
        /// <param name="a">x</param>
        /// <param name="a">x</param>
        public void Twice(int a) { }
        internal int Hidden;
        /// <inheritdoc/>
        public override string ToString() => Hidden++.ToString();
        /// <summary>See <see cref="Nowhere"/></summary>
        public void Cref() { }
        /// <summary>bad <b></summary>
        public void Unbalanced() { }
        /// misplaced
    }
    /// <summary>x</summary>
    public interface IShape { double Area(); }
    public enum Kinds { One }
}
#warning look at this
