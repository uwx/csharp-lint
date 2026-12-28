// rules: CA1308 CA1816 CA1849
using System;
using System.Threading.Tasks;

namespace P
{
    public interface ITransaction : IDisposable
    {
        void IDisposable.Dispose()
        {
        }
    }

    public class Runner
    {
        public async Task RunAsync(Exception ex, string digest)
        {
            Console.Error.WriteLine(ex);
            _ = digest[7..].ToLowerInvariant();
            await Task.CompletedTask;
        }
    }
}
