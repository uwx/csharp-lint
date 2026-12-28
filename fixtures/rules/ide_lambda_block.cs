// rules: IDE0053 IDE2002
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
            Func<int, int> a = x => { return x; };
            Func<int, int> b = x =>
            {
                return x + 1;
            };
            Func<int, int> c = x =>
            {
                return x
                    + 1;
            };
            Action d = () => { _f = 1; };
            Action e = () => { _f++; };
            Action<int> f = _ => { };
            Action g = () => { int z = 1; };
            Action h = () => { return; };
            Action i = () => { ; };
            Func<int> j = () => { /* why */ return 1; };
            Func<int> k = () => { return 1; /* why */ };
            Action m = () => { { L(l); } };
            Func<Task> n = async () => { await Task.Delay(1); };
            Func<Task<int>> o = async () => { return await Task.FromResult(1); };
            Action p = () => { throw new Exception(); };
            Func<Func<int>> q = () => { return () => { return 1; }; };
            Ev += (() => { L(l); });
            Func<int> r = () => _f; //~ IDE0053
            Action s = () => L(l); //~ IDE0053
            Action t = delegate { L(l); };
            var u = l.Select(x => { return x; }).ToList();
            Action<object> v = o2 => { if (o2 is null) throw new Exception(); };
            Func<int, int> w = x =>
#if DEBUG
            { return x; };
#else
            { return x + 1; };
#endif
            Action y = () => { l.Add(1); }; Func<ValueTask> aa = () => { return default; };
        }

        public void Blank()
        {
            if (_f > 1)
            {
                _f = 2;
            } // c

        } //~ IDE2002

        public int P
        {
            get
            {
                return 1;
            }

        } //~ IDE2002

        public int[] Arr = new[] {
            1

        };

        public void Blank2()
        {
            if (_f > 1) { _f = 3; }


        } //~ IDE2002

        public void Blank3()
        {
            Action a = () =>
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

    } //~ IDE2002

} //~ IDE2002
