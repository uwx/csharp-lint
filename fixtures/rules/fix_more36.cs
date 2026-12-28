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
            object? o; //~ MoveVariableDeclarationInsideLoopCondition
            while ((o = NextObject()) != null)
            {
                Console.WriteLine(o);
            }
        }

        [OperationContract(IsOneWay = true)]
        public static int OneWay() //~ OneWayOperationContractWithReturnType
        {
            return 1;
        }
    }
}
