// rules: RedundantDisableWarningComment CA1822 UnusedVariable ForCanBeConvertedToForeach
namespace DisableComments
{
    public class Sample
    {
#pragma warning disable CA1822 //~ RedundantDisableWarningComment
        public static int AlreadyStatic(int x) => x;
#pragma warning restore CA1822

#pragma warning disable CA1822
        public int NeedsStatic(int x) => x;
#pragma warning restore CA1822

        public static int Uses()
        {
            // ReSharper disable once UnusedVariable //~ RedundantDisableWarningComment
            int used = 1;
            return used;
        }

        public static int Discards(int seed)
        {
            // ReSharper disable once UnusedVariable
            int temporary = seed + 1;
            return 0;
        }

        public static int Loop(int[] values)
        {
            // ReSharper disable once ForCanBeConvertedToForeach
            // The comment does not end the suppression.
            for (int i = 0; i < values.Length; i++)
                Console.WriteLine(values[i]);
            return 0;
        }
    }
}
