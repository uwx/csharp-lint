// rules: Unity.InefficientMultidimensionalArrayUsage
namespace UnityEngine { public class Object { } }
namespace Multi
{
    public class T
    {
        private int[,] field = new int[2, 2];
        public int[,] Pub;
        private int[][] jagged = new int[2][];
        public void Use()
        {
            field[0, 0] = 1;
            Pub[0, 0] = 1;
            int[,] local = new int[2, 2];
            local[0, 1] = 2;
            int[,] escaped = new int[2, 2];
            var copy = escaped;
            int[,] assigned = Make();
            assigned[0, 0] = 1;
            int[,] unused = new int[2, 2];
            jagged[0][0] = 1;
        }
        private void UseThis() { this.field[1, 1] = 2; }
        private int[,] Make() => new int[2, 2];
        public void Param(int[,] p) { p[0, 0] = 1; }
    }
}
