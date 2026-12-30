// rules: SuggestVarOrType_BuiltInTypes SuggestVarOrType_SimpleTypes
namespace F;
public class C { }
public class A
{
    public void M((ushort Tag, C C)[] unions)
    {
        foreach ((var tag, var c) in unions)
            System.Console.WriteLine($"{tag}{c}");
    }
}
