// rules: CS1700
using System.Runtime.CompilerServices;

[assembly: InternalsVisibleTo("Bad,Name")] //~ CS1700
[assembly: InternalsVisibleTo("Good, Version=1.0.0.0, Culture=neutral, PublicKeyToken=null")]

namespace More
{
    public class A { }
}
