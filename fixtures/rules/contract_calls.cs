// rules: CA1062
using System;

namespace P
{
    public class C
    {
        private static string Normalize(string path) => path.Replace('\\', '/');

        public void Register(string path)
        {
            _ = Normalize(path); //~ CA1062
        }

        public void Init(Action<int> configure)
        {
            configure(1); //~ CA1062
        }
    }
}
