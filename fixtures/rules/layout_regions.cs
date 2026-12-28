// rules: BadDeclarationBracesLineBreaks BadEmptyBracesLineBreaks BadExpressionBracesLineBreaks IncorrectBlankLinesNearBraces MissingBlankLines MissingLinebreak RedundantBlankLines RedundantLinebreak

using System;
using System.Collections.Generic;
[assembly: CLSCompliant(false)] //~ MissingBlankLines
namespace G3 //~ MissingBlankLines
{
    using System.Linq;
    public delegate void D(int a); //~ MissingBlankLines
    #region Outer //~ MissingBlankLines
    public class A //~ MissingBlankLines
    {
        [Obsolete("a")]
        public int F1; //~ RedundantLinebreak
        [Obsolete("a long text that goes on and on")] //~ MissingBlankLines
        public int F2;
        [Obsolete("a")] [CLSCompliant(false)] //~ MissingBlankLines
        public int F3; //~ RedundantLinebreak
        #region Inner //~ MissingBlankLines
        #endregion //~ MissingBlankLines
        #region Inner2 //~ MissingBlankLines

        public int F4;

        #endregion
        // comment //~ MissingBlankLines
        public int F5;
        // comment //~ MissingBlankLines
        public int F6;

        // comment
        public int F7;
        public int F8; //~ MissingBlankLines
        /* c */ //~ MissingBlankLines
        public int F9;
        public int G1; // c
        public int G2;
        #if X
        public int G3;
        #endif
        public int G4;
        public void M() //~ MissingBlankLines
        {
            #region In
            int a = 1; //~ MissingBlankLines
            #endregion //~ MissingBlankLines
            if (a == 1) a++; //~ MissingBlankLines
            else
            {
                a--;
            }
            a++; //~ MissingBlankLines
            if (a == 1)
            {
                a++;
            }
            else a--;
            a++; //~ MissingBlankLines
            int L(int x) => x;
            a++;
            int K(int x) //~ MissingBlankLines
            {
                return x;
            }
            // c //~ MissingBlankLines
            a = L(a) + K(a);
            foreach (var x in new[] { 1 })
                if (x == 1)
                {
                    a++;
                }
            a++; //~ MissingBlankLines
            unchecked
            {
                a++;
            }
            a++; //~ MissingBlankLines



            a++; //~ RedundantBlankLines
        }

        /// <summary>c</summary>

        public void N() //~ RedundantBlankLines
        {
            Action x = () =>
            {

                N(); //~ IncorrectBlankLinesNearBraces

            }; //~ IncorrectBlankLinesNearBraces
            x();
            switch (F1)
            {

                case 1: //~ IncorrectBlankLinesNearBraces

                    break;

                case 2:
                {
                    break;
                }
                case 3:
                    N();
                    break;

            } //~ IncorrectBlankLinesNearBraces
        }
        public int this[int i] => i; //~ MissingBlankLines
        public static A operator +(A a, A b) => a;
        public static A operator -(A a, A b) => a;
        ~A() { } //~ BadEmptyBracesLineBreaks
        /** <summary>d</summary> */ //~ MissingBlankLines

        public void O() { } //~ BadEmptyBracesLineBreaks RedundantBlankLines
    }
    #endregion //~ MissingBlankLines
    public interface I { } //~ BadDeclarationBracesLineBreaks BadEmptyBracesLineBreaks MissingBlankLines
    public record R(int A); //~ MissingBlankLines
    public record S(int A); //~ MissingBlankLines
    public struct T { } //~ BadDeclarationBracesLineBreaks BadEmptyBracesLineBreaks MissingBlankLines
}
