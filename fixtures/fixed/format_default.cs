// rules: IDE0055
using System;
using System.Collections.Generic;

namespace Fixtures.Formatting
{
    /// <summary>
    /// Indented by two.
    /// </summary>
    public class Shapes<T> : Base where T : class
    {
        private int value = 1;
        public int Value { get; set; }
        public int Other
        {
            get { return value; }
            set => this.value = value;
        }

        public void Calls(int a, int b)
        {
            if (a > b)
            {
                Calls(b, a);
            }
            else
            {
                Calls(b, a);
            }
            for (int i = 0; i < a; i++) { b += i; }
            switch (a)
            {
                case 1: b = 2; break;
                case 2:
                    {
                        b = 3;
                        break;
                    }
                default:
                    b = (int)4L;
                    break;
            }
            // A comment that is too far left.
            var list = new List<int> { 1, 2, 3 };
            var item = new Shapes<T>
            {
                value = 1,
                Value = 2
            };
            int[] table = {
            1,  2,
            10, 20,
        };
            Action<int> action = x =>
            {
                Calls(x, -x);
            };
            var text = b switch { 1 => "a", _ => "b" };
            while (a > 0)
                a--;
            try { a++; } catch { }
        again:
            if (a > 1) goto again;
#pragma warning disable format
        a   =   b;
#pragma warning restore format
      }

#if DEBUG
        #region Debug
        public int Debug => 1;
        #endregion
#endif
    }

    public class Base { }

    public enum Kind { One, Two, Three }
}
