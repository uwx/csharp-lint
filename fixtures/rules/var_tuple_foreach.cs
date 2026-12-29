// rules: SuggestVarOrType_BuiltInTypes SuggestVarOrType_SimpleTypes
namespace F;
public class C { }
public class A
{
    public void M((ushort Tag, C C)[] unions)
    {
        foreach ((ushort tag, C c) in unions) //~ SuggestVarOrType_BuiltInTypes SuggestVarOrType_SimpleTypes
            System.Console.WriteLine($"{tag}{c}");
    }
}
