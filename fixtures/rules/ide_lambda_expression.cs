// rules: IDE0053
using System;
using System.Collections.Generic;
using System.Linq;
using System.Threading.Tasks;

namespace I2
{
    public class A
    {
        private int _f;
        public event Action? Ev;

        public void L(List<int> l)
        {
            Func<int, int> a = x => { return x; }; //~ IDE0053
            Func<int, int> b = x => //~ IDE0053
            {
                return x + 1;
            };
            Func<int, int> c = x =>
            {
                return x
                    + 1;
            };
            Action d = () => { _f = 1; }; //~ IDE0053
            Action e = () => { _f++; }; //~ IDE0053
            Action<int> f = _ => { };
            Action g = () => { int z = 1; };
            Action h = () => { return; };
            Action i = () => { ; };
            Func<int> j = () => { /* why */ return 1; }; //~ IDE0053
            Func<int> k = () => { return 1; /* why */ }; //~ IDE0053
            Action m = () => { { L(l); } };
            Func<Task> n = async () => { await Task.Delay(1); }; //~ IDE0053
            Func<Task<int>> o = async () => { return await Task.FromResult(1); }; //~ IDE0053
            Action p = () => { throw new Exception(); }; //~ IDE0053
            Func<Func<int>> q = () => { return () => { return 1; }; }; //~ IDE0053 IDE0053
            Ev += (() => { L(l); }); //~ IDE0053
            Func<int> r = () => _f;
            Action s = () => L(l);
            Action t = delegate { L(l); };
            var u = l.Select(x => { return x; }).ToList(); //~ IDE0053
            Action<object> v = o2 => { if (o2 is null) throw new Exception(); };
            Func<int, int> w = x => //~ IDE0053
#if DEBUG
            { return x; };
#else
            { return x + 1; };
#endif
            Action y = () => { l.Add(1); }; Func<ValueTask> aa = () => { return default; }; //~ IDE0053 IDE0053
        }

        public void Blank()
        {
            if (_f > 1)
            {
                _f = 2;
            } // c

        }

        public int P
        {
            get
            {
                return 1;
            }

        }

        public int[] Arr = new[] {
            1

        };

        public void Blank2()
        {
            if (_f > 1) { _f = 3; }


        }

        public void Blank3()
        {
            Action a = () => //~ IDE0053
            {
                L([]);
            }

            ;
            if (_f > 1)
            {
                _f = 1;
            }
            // text

        }

        public void Blank4() { if (_f > 1) { _f = 1; } }

    }

}
