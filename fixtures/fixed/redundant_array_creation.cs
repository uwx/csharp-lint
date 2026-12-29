// rules: RedundantArrayCreationExpression
namespace ArrayCreation
{
    public class Sample
    {
        private readonly string[,] _grid = { { "", "" }, { "", "" } };
        private int[] _numbers = { 1, 2, 3 };
        private int[] _implicit = { 1, 2 };
        private int[] _empty = { };
        private int[] _sized = new int[3] { 1, 2, 3 };
        private int[] _noInitializer = new int[3];
        public int[] Property { get; } = { 4, 5 };

        public void Local()
        {
            int[] local = { 6 };
            var inferred = new int[] { 7 };
            int[] assigned;
            assigned = new int[] { 8 };
        }
    }
}
