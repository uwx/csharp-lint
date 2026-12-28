// rules: WithExpressionModifiesAllMembers
namespace More55;

public record Record55
{
    public int Value { get; init; }
    public string Name { get; init; } = "";
}

public static class Copy
{
    public static void F()
    {
        var item = new Record55() with { Value = 42, Name = "test" }; //~ WithExpressionModifiesAllMembers
        System.Console.WriteLine(item);
    }
}
