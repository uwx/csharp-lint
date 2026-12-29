// rules: Unity.InefficientMultidimensionalArrayUsage
namespace UnityEngine { public class Object { } }
namespace Multi
{
    public class T
    {
        private int[,] field = new int[2, 2]; //~ Unity.InefficientMultidimensionalArrayUsage
        public int[,] Pub;
        private int[][] jagged = new int[2][];
        public void Use()
        {
            field[0, 0] = 1; //~ Unity.InefficientMultidimensionalArrayUsage
            Pub[0, 0] = 1;
            int[,] local = new int[2, 2]; //~ Unity.InefficientMultidimensionalArrayUsage
            local[0, 1] = 2; //~ Unity.InefficientMultidimensionalArrayUsage
            int[,] escaped = new int[2, 2];
            var copy = escaped;
            int[,] assigned = Make();
            assigned[0, 0] = 1; //~ Unity.InefficientMultidimensionalArrayUsage
            int[,] unused = new int[2, 2]; //~ Unity.InefficientMultidimensionalArrayUsage
            jagged[0][0] = 1;
        }
        private void UseThis() { this.field[1, 1] = 2; } //~ Unity.InefficientMultidimensionalArrayUsage
        private int[,] Make() => new int[2, 2];
        public void Param(int[,] p) { p[0, 0] = 1; }
    }
}
