// rules: UseNameofExpressionForPartOfTheString
using System;
[AttributeUsage(AttributeTargets.All)]
sealed class TestCaseSourceAttribute : Attribute
{
    public TestCaseSourceAttribute(Type type, string name) { }
}
static class TestCaseGenerator
{
    public static void Generate() { }
    public static int Count => 1;
}
class UseNameofPart
{
    [TestCaseSource(typeof(TestCaseGenerator), nameof(TestCaseGenerator.Generate))]
    public void Test1() { }
    [TestCaseSource(typeof(TestCaseGenerator), nameof(TestCaseGenerator.Count))]
    public void Test2() { }
    [TestCaseSource(typeof(TestCaseGenerator), "Missing")]
    public void Test3() { }
}
