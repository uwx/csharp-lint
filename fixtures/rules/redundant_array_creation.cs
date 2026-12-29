// rules: RedundantArrayCreationExpression
namespace ArrayCreation
{
    public class Sample
    {
        private readonly string[,] _grid = new string[,] { { "", "" }, { "", "" } }; //~ RedundantArrayCreationExpression
        private int[] _numbers = new int[] { 1, 2, 3 }; //~ RedundantArrayCreationExpression
        private int[] _implicit = new[] { 1, 2 }; //~ RedundantArrayCreationExpression
        private int[] _empty = new int[] { }; //~ RedundantArrayCreationExpression
        private int[] _sized = new int[3] { 1, 2, 3 };
        private int[] _noInitializer = new int[3];
        public int[] Property { get; } = new int[] { 4, 5 }; //~ RedundantArrayCreationExpression

        public void Local()
        {
            int[] local = new int[] { 6 }; //~ RedundantArrayCreationExpression
            var inferred = new int[] { 7 };
            int[] assigned;
            assigned = new int[] { 8 };
        }
    }
}
