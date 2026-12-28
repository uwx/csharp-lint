// rules: IDE0004 IDE0008 IDE0010 IDE0011 IDE0017 IDE0018 IDE0019 IDE0020 IDE0022 IDE0026 IDE0027 IDE0028 IDE0029 IDE0030 IDE0031 IDE0032 IDE0039 IDE0040 IDE0041 IDE0044 IDE0045 IDE0046 IDE0048 IDE0051 IDE0052 IDE0054 IDE0056 IDE0058 IDE0059 IDE0060 IDE0062 IDE0066 IDE0071 IDE0072 IDE0078 IDE0083 IDE0090 IDE0100 IDE0120 IDE0170 IDE0180 IDE0200 IDE0230 IDE0251 IDE0300 IDE0301 IDE0330 IDE1005
using System;
using System.Collections.Generic;
using System.IO;
using System.Linq;
using System.Text; //~

namespace Styles
{
    class Animal { public string Name; public Animal Next; public int Age { get; set; } public void Speak() { } } //~ IDE0040
    struct Pair { public int A; public readonly int Sum() => A; public int Twice() => A * 2; } //~ IDE0022 IDE0040 IDE0251
    enum Mood { Good, Bad, Odd } //~ IDE0040

    class Samples //~ IDE0040
    {
        private int _field; //~ IDE0032
        private int _writtenOnce = 1; //~ IDE0044
        private readonly object _gate = new object(); //~ IDE0090 IDE0330
        int implicitPrivate; //~ IDE0040 IDE0051
        private static int s_counter; //~ IDE0052
        private int UnusedPrivate() { return 1; } //~ IDE0051

        public Samples() { _field = 0; }

        public int this[int i] { get { return i; } } //~ IDE0026
        public int Prop { get { return _field; } set { _field = value; } } //~ IDE0027
        public static Samples operator +(Samples a, Samples b) { return a; } //~ IDE0060
        public static implicit operator int(Samples s) { return 1; } //~ IDE0060

        public void Casts(object o, string s, Animal a, int n)
        {
            var x = (int)n; //~ IDE0004 IDE0008
            var str = o as string; //~ IDE0008 IDE0019
            if (str != null) { Console.WriteLine(str); }
            if (o is Animal) { var animal = (Animal)o; Console.WriteLine(animal.Name); } //~ IDE0008 IDE0020
            if (!(o is Animal)) { return; } //~ IDE0078 IDE0083
            if (object.ReferenceEquals(o, null)) { return; } //~ IDE0041
            string text = s != null ? s : "none"; //~ IDE0029
            string next = a != null ? a.Name : null; //~ IDE0031
            if (a != null) { a.Speak(); } //~ IDE0031
            if (s == null) { throw new ArgumentNullException(nameof(s)); }
            _field = _field + 1; //~ IDE0054
            this._field = 2;
            this.Casts(null, null, null, 0);
            Int32 boxed = 3;
            Console.WriteLine(x + text + next + boxed);
        }

        public string Initializers(bool flag)
        {
            var a = new Animal(); //~ IDE0008 IDE0017
            a.Name = "x"; //~ IDE0017
            a.Age = 3; //~ IDE0017
            var list = new List<int>(); //~ IDE0008 IDE0028
            list.Add(1); //~ IDE0028
            list.Add(2); //~ IDE0028
            int[] array = new int[] { 1, 2 }; //~ IDE0300
            List<int> l2 = new List<int> { 1, 2 }; //~ IDE0028 IDE0090
            Animal explicitType = new Animal(); //~ IDE0090
            int number = 5;
            if (flag == true) { number = 6; } //~ IDE0100
            if (flag) number = 7; //~ IDE0011
            foreach (var i in list) number += i; //~ IDE0008 IDE0011
            var tuple = (a: 1, b: 2); //~ IDE0008
            var sub = "hello".Substring(1, 3); //~ IDE0008
            var last = array[array.Length - 1]; //~ IDE0008 IDE0056
            return string.Format("{0} {1}", number, a.Name) + $"{number.ToString()}" + tuple + sub + last + l2.Count + explicitType.Name; //~ IDE0071
        }

        public int Conditionals(bool flag, Mood mood) //~ IDE0060
        {
            int r;
            if (flag) { r = 1; } else { r = 2; } //~ IDE0045
            if (r > 3) { return 1; } else { return 2; } //~ IDE0046
        }

        public string Switches(Mood mood)
        {
            switch (mood) //~ IDE0010 IDE0066
            {
                case Mood.Good: return "g";
                case Mood.Bad: return "b";
                default: return "o";
            }
        }

        public void Missing(Mood mood)
        {
            switch (mood) { case Mood.Good: Console.WriteLine(); break; } //~ IDE0010
            var name = mood switch { Mood.Good => "g", Mood.Bad => "b" }; //~ IDE0008 IDE0072
            Console.WriteLine(name);
        }

        public void Delegates()
        {
            Func<int, int> f = delegate (int x) { return x + 1; }; //~ IDE0039
            Func<int, int> g = x => { return x + 1; }; //~ IDE0039
            Func<int, int> h = x => Math.Abs(x); //~ IDE0039 IDE0200
            int Local(int q) { return q + 1; } //~ IDE0062
            EventHandler handler = null;
            if (handler != null) { handler(this, EventArgs.Empty); } //~ IDE1005
            Console.WriteLine(f(1) + g(1) + h(2) + Local(1));
        }

        public void Using(string path)
        {
            using (var reader = new StreamReader(path)) //~ IDE0008
            {
                Console.WriteLine(reader.ReadLine());
            }
            int value; //~ IDE0018
            if (int.TryParse(path, out value)) { Console.WriteLine(value); }
            var unused = Compute(); //~ IDE0008 IDE0059
            Compute(); //~ IDE0058
            int parens = (1 + 2) * 3 + (4 * 5); //~ IDE0048
            var t = typeof(List<int>).Name; //~ IDE0008
            var d = default(int); //~ IDE0008
            var hash = 17; //~ IDE0008
            hash = hash * 31 + _field.GetHashCode(); //~ IDE0048
            Console.WriteLine(parens + t + d + hash);
        }

        private static int Compute() => 1; //~ IDE0022

        public void Swap(int a, int b)
        {
            int tmp = a; //~ IDE0180
            a = b;
            b = tmp;
            Console.WriteLine(a + b);
        }

        public override int GetHashCode()
        {
            var hashCode = 339610899; //~ IDE0008
            hashCode = hashCode * -1521134295 + _field.GetHashCode(); //~ IDE0048
            hashCode = hashCode * -1521134295 + _writtenOnce.GetHashCode(); //~ IDE0048
            return hashCode;
        }

        public bool Patterns(object o, int n, char c)
        {
            if (n == 1 || n == 2) { return true; } //~ IDE0078
            var and = n > 1 && n < 5; //~ IDE0008 IDE0078
            return c >= 'a' && c <= 'z' || and || o is int == false; //~ IDE0048 IDE0100
        }

        public void UnusedParameter(int used, int unused) { Console.WriteLine(used); } //~ IDE0060
        private void PrivateUnusedParameter(int unused) { } //~ IDE0060
        public void Nullables(int? n, Animal a) { var v = n.HasValue ? n.Value : 0; if (a is Animal { Next: { Age: 1 } }) { Console.WriteLine(v); } PrivateUnusedParameter(1); s_counter++; } //~ IDE0008 IDE0030 IDE0170
        public string Interp(int n) { return "a" + n.ToString() + "b"; }
        public byte[] Bytes() { return new byte[] { 65, 66, 67 }; } //~ IDE0230 IDE0300
        public IEnumerable<int> Query(List<int> xs) { return xs.Where(x => x > 1).ToList().Select(x => x); }
        public bool AnyMatch(List<int> xs) { return xs.Where(x => x > 1).Any(); } //~ IDE0120
        public int[] Arr() { return Array.Empty<int>(); } //~ IDE0301
        public void Lock() { lock (_gate) { } ; }
    }
}
