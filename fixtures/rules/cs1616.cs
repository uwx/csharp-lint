// rules: CS1616
using System.Reflection;

[assembly: AssemblyKeyFile("key.snk")] //~ CS1616

namespace More
{
    public class A { }
}
