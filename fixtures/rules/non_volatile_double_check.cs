// rules: NonVolatileFieldInDoubleCheckLocking
using System;

namespace More
{
    public class Foo
    {
        private static Foo? _instance;
        private static readonly object _lock = new();

        public static Foo Instance
        {
            get
            {
                if (_instance == null)
                {
                    lock (_lock)
                    {
                        if (_instance == null)
                        {
                            _instance = new Foo(); //~ NonVolatileFieldInDoubleCheckLocking
                        }
                    }
                }
                return _instance;
            }
        }
    }

    public class Bar
    {
        private static volatile Bar? _instance;
        private static readonly object _lock = new();

        public static Bar Instance
        {
            get
            {
                if (_instance == null)
                {
                    lock (_lock)
                    {
                        if (_instance == null)
                        {
                            _instance = new Bar();
                        }
                    }
                }
                return _instance;
            }
        }
    }
}
