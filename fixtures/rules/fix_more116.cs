// rules: ConstructorInitializerLoop
using System;

namespace More116;

public class Loop
{
    public Loop() : this(1) { } //~ ConstructorInitializerLoop
    public Loop(int x) : this() { Console.WriteLine(x); } //~ ConstructorInitializerLoop
}
