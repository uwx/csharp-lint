// rules: ReturnOfTaskProducedByUsingVariable ServiceContractWithoutOperations
using System;
using System.IO;
using System.Threading.Tasks;

namespace System.ServiceModel
{
    public sealed class ServiceContractAttribute : Attribute { }
    public sealed class OperationContractAttribute : Attribute { }
}

namespace More50
{
    using System.ServiceModel;

    public class ReturnTask
    {
        private async Task<string> ReadAsync(string path)
        {
            using var reader = File.OpenText(path);
            return reader.ReadToEndAsync(); //~ ReturnOfTaskProducedByUsingVariable
        }

        public Task<string> Go(string path) => ReadAsync(path);
    }

    [ServiceContract]
    public interface ISvcE //~ ServiceContractWithoutOperations
    {
        void A();
    }
}
