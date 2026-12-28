// rules: ASP0018
using System;
using System.Threading.Tasks;

namespace Microsoft.AspNetCore.Builder
{
    public static class EndpointRouteBuilderExtensions
    {
        public static void MapGet(this object app, string pattern, Delegate handler) { }
    }
}

namespace More19
{
    using Microsoft.AspNetCore.Builder;

    public static class Routes
    {
        public static void Run(object app)
        {
            app.MapGet("/e1/{x}", () => ""); //~ ASP0018
            app.MapGet("/e2/{x}/{y}", (int x) => x); //~ ASP0018
            app.MapGet("/e3/{x:int}", (string s) => s); //~ ASP0018
            app.MapGet("/e4/{x?}", () => ""); //~ ASP0018
            app.MapGet("/e5/{x}", (string x) => x);
            app.MapGet("/e6/{x}", Run); //~ ASP0018
        }
    }
}
