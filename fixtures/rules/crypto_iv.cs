// rules: CA5402
using System;

namespace System.Security.Cryptography
{
    public class SymmetricAlgorithm
    {
        public object CreateEncryptor(byte[] key, byte[] iv) => new object();
    }
}

namespace More
{
    public class Crypto
    {
        public void F(byte[] key, byte[] iv)
        {
            var alg = new System.Security.Cryptography.SymmetricAlgorithm();
            alg.CreateEncryptor(key, iv); //~ CA5402
        }
    }
}
