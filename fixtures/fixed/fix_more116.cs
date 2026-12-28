// rules: ConstructorInitializerLoop
using System;

namespace More116;

public class Loop
{
    public Loop() : this(1) { }
    public Loop(int x) : this() { Console.WriteLine(x); }
}
