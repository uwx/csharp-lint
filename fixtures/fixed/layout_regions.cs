// rules: BadDeclarationBracesLineBreaks BadEmptyBracesLineBreaks BadExpressionBracesLineBreaks IncorrectBlankLinesNearBraces MissingBlankLines MissingLinebreak RedundantBlankLines RedundantLinebreak

using System;
using System.Collections.Generic;

[assembly: CLSCompliant(false)]

namespace G3
{
    using System.Linq;

    public delegate void D(int a);

    #region Outer

    public class A
    {
        [Obsolete("a")] public int F1;

        [Obsolete("a long text that goes on and on")]
        public int F2;

        [Obsolete("a")] [CLSCompliant(false)] public int F3;

        #region Inner

        #endregion

        #region Inner2

        public int F4;

        #endregion

        // comment
        public int F5;

        // comment
        public int F6;

        // comment
        public int F7;

        public int F8;

        /* c */
        public int F9;
        public int G1; // c
        public int G2;
        #if X
        public int G3;
        #endif
        public int G4;

        public void M()
        {
            #region In

            int a = 1;

            #endregion

            if (a == 1) a++;
            else
            {
                a--;
            }

            a++;
            if (a == 1)
            {
                a++;
            }
            else a--;

            a++;
            int L(int x) => x;
            a++;

            int K(int x)
            {
                return x;
            }

            // c
            a = L(a) + K(a);
            foreach (var x in new[] { 1 })
                if (x == 1)
                {
                    a++;
                }

            a++;
            unchecked
            {
                a++;
            }

            a++;


            a++;
        }

        /// <summary>c</summary>
        public void N()
        {
            Action x = () =>
            {
                N();
            };
            x();
            switch (F1)
            {
                case 1:

                    break;

                case 2:
                {
                    break;
                }
                case 3:
                    N();
                    break;
            }
        }

        public int this[int i] => i;
        public static A operator +(A a, A b) => a;
        public static A operator -(A a, A b) => a;
        ~A() { }

        /** <summary>d</summary> */
        public void O() { }
    }

    #endregion

    public interface I { }

    public record R(int A);

    public record S(int A);

    public struct T { }
}
