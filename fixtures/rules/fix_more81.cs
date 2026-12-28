// rules: UnusedPositionalParameterCompiler
namespace More81;

public record P3(int X) //~ UnusedPositionalParameterCompiler
{
    public int Y { get; }
    public int X { get; } = 1;
}
