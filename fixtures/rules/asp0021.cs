// rules: ASP0021
using System.Threading.Tasks;

namespace Microsoft.AspNetCore.Http
{
    public class HttpContext { }
}

namespace System.Reflection
{
    public class ParameterInfo { }
}

namespace More
{
    public class Model
    {
        public static Task<Model?> BindAsync(Microsoft.AspNetCore.Http.HttpContext context, System.Reflection.ParameterInfo parameter) => null!; //~ ASP0021
        public static ValueTask<Model?> BindAsyncOk(Microsoft.AspNetCore.Http.HttpContext context, System.Reflection.ParameterInfo parameter) => default;
    }
}
