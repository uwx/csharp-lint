// rules: PossibleMultipleWriteAccessInDoubleCheckLocking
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
                            _instance = new Foo(); //~ PossibleMultipleWriteAccessInDoubleCheckLocking
                            _instance = new Foo(); //~ PossibleMultipleWriteAccessInDoubleCheckLocking
                        }
                    }
                }
                return _instance;
            }
        }
    }
}
