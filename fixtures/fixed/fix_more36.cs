// rules: MoveVariableDeclarationInsideLoopCondition OneWayOperationContractWithReturnType
using System;

namespace System.ServiceModel
{
    public sealed class OperationContractAttribute : Attribute
    {
        public bool IsOneWay { get; set; }
    }
}

namespace More36
{
    using System.ServiceModel;

    public static class Loops
    {
        private static object? NextObject() => null;

        public static void F()
        {
            while (NextObject() is { } o)
            {
                Console.WriteLine(o);
            }
        }

        [OperationContract()]
        public static int OneWay()
        {
            return 1;
        }
    }
}
