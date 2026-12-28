// rules: CA1308 CA1816 CA1849
using System;
using System.Threading.Tasks;

namespace P
{
    public interface ITransaction : IDisposable
    {
        void IDisposable.Dispose() //~ CA1816
        {
        }
    }

    public class Runner
    {
        public async Task RunAsync(Exception ex, string digest)
        {
            Console.Error.WriteLine(ex); //~ CA1849
            _ = digest[7..].ToLowerInvariant(); //~ CA1308
            await Task.CompletedTask;
        }
    }
}
