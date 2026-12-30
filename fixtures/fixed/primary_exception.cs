// rules: ConvertToPrimaryConstructor
using System;
namespace F;
public class E : Exception
{
    public E(string m) : base(m) { }
    public E(string m, Exception i) : base(m, i) { }
}
