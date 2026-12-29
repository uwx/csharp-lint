// rules: CS0435 CS0437
namespace System.Console
{
    public class C { }
}

namespace System
{
    public class Text { }
}

public class Use
{
    public System.Console.C A; //~ CS0435
    public System.Text B; //~ CS0437
}
