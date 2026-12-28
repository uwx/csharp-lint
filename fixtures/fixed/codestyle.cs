// rules: IDE0004 IDE0008 IDE0010 IDE0011 IDE0017 IDE0018 IDE0019 IDE0020 IDE0022 IDE0026 IDE0027 IDE0028 IDE0029 IDE0030 IDE0031 IDE0032 IDE0039 IDE0040 IDE0041 IDE0044 IDE0045 IDE0046 IDE0048 IDE0051 IDE0052 IDE0054 IDE0056 IDE0058 IDE0059 IDE0060 IDE0062 IDE0066 IDE0071 IDE0072 IDE0078 IDE0083 IDE0090 IDE0100 IDE0120 IDE0170 IDE0180 IDE0200 IDE0230 IDE0251 IDE0300 IDE0301 IDE0330 IDE1005
using System;
using System.Collections.Generic;
using System.IO;
using System.Linq;
using System.Text;

namespace Styles
{
    internal class Animal { public string Name; public Animal Next; public int Age { get; set; } public void Speak() { } }
    internal struct Pair { public int A; public readonly int Sum()
    {
        return A;
    } public readonly int Twice()
    {
        return A * 2;
    } }
    internal enum Mood { Good, Bad, Odd }

    internal class Samples
    {
        private readonly int _writtenOnce = 1;
        private readonly System.Threading.Lock _gate = new System.Threading.Lock();
        private int implicitPrivate;
        private static int s_counter;

        public Samples() { Prop = 0; }

        public int this[int i] => i;
        public int Prop { get; set; }
        public static Samples operator +(Samples a, Samples b) { return a; }
        public static implicit operator int(Samples s) { return 1; }

        public void Casts(object o, string s, Animal a, int n)
        {
            var x = n;
            if (o is string str) { Console.WriteLine(str); }
            if (o is Animal animal) {  Console.WriteLine(animal.Name); }
            if (o is not Animal) { return; }
            if (o is null) { return; }
            string text = s ?? "none";
            string next = a?.Name;
            a?.Speak();
            if (s == null) { throw new ArgumentNullException(nameof(s)); }
            Prop += 1;
            this.Prop = 2;
            this.Casts(null, null, null, 0);
            Int32 boxed = 3;
            Console.WriteLine(x + text + next + boxed);
        }

        public string Initializers(bool flag)
        {
            var a = new Animal()
            {
                Name = "x",
                Age = 3,
            };
            var list = new List<int>()
            {
                1,
                2,
            };
            int[] array = [1, 2];
            List<int> l2 = [1, 2];
            Animal explicitType = new Animal();
            int number = 5;
            if (flag) { number = 6; }
            if (flag) number = 7;
            foreach (var i in list) number += i;
            var tuple = (a: 1, b: 2);
            var sub = "hello".Substring(1, 3);
            var last = array[^1];
            return string.Format("{0} {1}", number, a.Name) + $"{number}" + tuple + sub + last + l2.Count + explicitType.Name;
        }

        public int Conditionals(bool flag, Mood mood)
        {
            int r;
            r = flag ? 1 : 2;
            return r > 3 ? 1 : 2;
        }

        public string Switches(Mood mood)
        {
            return mood switch
            {
                Mood.Good => "g",
                Mood.Bad => "b",
                _ => "o",
            };
        }

        public void Missing(Mood mood)
        {
            switch (mood) { case Mood.Good: Console.WriteLine(); break; 
                case Mood.Bad:
                case Mood.Odd:
                    break;
            }
            var name = mood switch { Mood.Good => "g", Mood.Bad => "b", 
            Mood.Odd => throw new System.NotImplementedException(),
            };
            Console.WriteLine(name);
        }

        public void Delegates()
        {
            Func<int, int> f = delegate (int x) { return x + 1; };
            static int g(int x) { return x + 1; }
            static int h(int x) => Math.Abs(x);
            static int Local(int q) { return q + 1; }
            EventHandler handler = null;
            handler?.Invoke(this, EventArgs.Empty);
            Console.WriteLine(f(1) + g(1) + h(2) + Local(1));
        }

        public void Using(string path)
        {
            using (var reader = new StreamReader(path))
            {
                Console.WriteLine(reader.ReadLine());
            }
            if (int.TryParse(path, out int value)) { Console.WriteLine(value); }
            var unused = Compute();
            _ = Compute();
            int parens = (1 + 2) * 3 + (4 * 5);
            var t = typeof(List<int>).Name;
            var d = default(int);
            var hash = 17;
            hash = hash * 31 + Prop.GetHashCode();
            Console.WriteLine(parens + t + d + hash);
        }

        private static int Compute()
        {
            return 1;
        }

        public void Swap(int a, int b)
        {
            (a, b) = (b, a);
            Console.WriteLine(a + b);
        }

        public override int GetHashCode()
        {
            var hashCode = 339610899;
            hashCode = hashCode * -1521134295 + Prop.GetHashCode();
            hashCode = hashCode * -1521134295 + _writtenOnce.GetHashCode();
            return hashCode;
        }

        public bool Patterns(object o, int n, char c)
        {
            if (n is 1 or 2) { return true; }
            var and = n is > 1 and < 5;
            return c >= 'a' && c <= 'z' || and || o is not int;
        }

        public void UnusedParameter(int used, int unused) { Console.WriteLine(used); }
        private void PrivateUnusedParameter(int unused) { }
        public void Nullables(int? n, Animal a) { var v = n ?? 0; if (a is Animal { Next.Age: 1 }) { Console.WriteLine(v); } PrivateUnusedParameter(1); s_counter++; }
        public string Interp(int n) { return "a" + n.ToString() + "b"; }
        public byte[] Bytes() { return "ABC"u8.ToArray(); }
        public IEnumerable<int> Query(List<int> xs) { return xs.Where(x => x > 1).ToList().Select(x => x); }
        public bool AnyMatch(List<int> xs) { return xs.Any(x => x > 1); }
        public int[] Arr() { return []; }
        public void Lock() { lock (_gate) { } ; }
    }
}
