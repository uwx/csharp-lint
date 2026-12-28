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
        public int Legs; //~ CS0108
        public void Speak() { } //~ CS0114
        public void Walk(int steps) { } //~ CS0108
        public void Walk(string where) { }
        public int Age => 2; //~ CS0114
        public class Food { } //~ CS0108
        public new void Bark() { } //~ CS0109
        public new void Walk(long steps) { } //~ CS0109
        public override void Whisper() { } //~ CS0672
        public static void Main2() { new Dog().Legs = 1; new Dog().Shout(); new Animal().Whisper(); Console.WriteLine(new Dog().Legs); } //~ CS0612 CS0618
        [Obsolete] public static void Old() { new Dog().Shout(); }
    }

    internal class Fields
    {
        private int _never; //~ CS0169
        private int _assigned = 3; //~ CS0414
        private int _onlyRead; //~ CS0649
        private int _used;
        private static string s_onlyRead; //~ CS0649
        internal string Unset; //~ CS0649
        private readonly int _ctor; //~ CS0414
        private int _written; //~ CS0414
        public event EventHandler Unused; //~ CS0067
        public event EventHandler Raised;
        public Fields() { _ctor = 1; _written = 2; }
        public int Sum() { _used++; Raised?.Invoke(this, EventArgs.Empty); return _onlyRead + _used + (s_onlyRead + Unset).Length; }
    }

    internal class Equal //~ CS0659
    {
        public int X; //~ CS0649
        public override bool Equals(object o) => o is Equal e && e.X == X;
    }

    internal class Operators //~ CS0660 CS0661
    {
        public static bool operator ==(Operators a, Operators b) => true;
        public static bool operator !=(Operators a, Operators b) => false;
    }

    internal class Flow
    {
        public static int Unreachable(int n)
        {
            return n;
            Console.WriteLine(n); //~ CS0162
        }
        public static void AfterLoop()
        {
            while (true) { }
            Console.WriteLine(); //~ CS0162
        }
        public static void AfterBreakable(int n)
        {
            while (true) { if (n++ > 3) break; }
            Console.WriteLine();
        }
        public static int Constant()
        {
            if (false) { Console.WriteLine("no"); } //~ CS0162
            for (int i = 0; ; i++) { throw new Exception(); i++; } //~ CS0162
        }
        public static int Switches(int n)
        {
            switch (n) { case 1: return 1; default: throw new Exception(); }
            return 2; //~ CS0162
        }
        public static int Tries()
        {
            try { return 1; } finally { Console.WriteLine(); }
            return 2; //~ CS0162
        }
        public static void Conditions(int n, bool b, string s, object o, byte y, uint u)
        {
            if (b = true) { } //~ CS0665
            if (n == null) { } //~ CS0472
            if (n is int) { } //~ CS0183
            if (s is object) { }
            if (o == s) { } //~ CS0252
            if (s == o) { } //~ CS0253
            if (y == 300) { } //~ CS0652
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
        public void M<T>(T t) { } //~ CS0693
        public class Inner<T> { } //~ CS0693
        public void Ok<U>(U t) { }
    }

    internal class Finals { protected virtual void Finalize() { } } //~ CS0465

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
#warning look at this //~ CS1030
