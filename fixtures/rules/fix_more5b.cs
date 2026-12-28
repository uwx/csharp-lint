// rules: StructuredMessageTemplateProblem AssignNullToNotNullAttribute
#nullable enable
using System;
using System.Diagnostics.CodeAnalysis;

namespace Microsoft.Extensions.Logging
{
    public interface ILogger { }
    public static class LoggerExtensions
    {
        public static void LogInformation(this ILogger logger, string message) { }
        public static void LogError(this ILogger logger, string message, params object[] args) { }
    }
}

namespace More5b
{
    using Microsoft.Extensions.Logging;

    public static class Logs
    {
        public static void Run(ILogger logger)
        {
            logger.LogInformation("ok {name}"); //~ StructuredMessageTemplateProblem
            logger.LogInformation("bad { name"); //~ StructuredMessageTemplateProblem
            logger.LogInformation("bad } name"); //~ StructuredMessageTemplateProblem
            logger.LogInformation("bad {{ok}} }"); //~ StructuredMessageTemplateProblem
            logger.LogError("bad {x} {x}", 1, 2);
        }
    }

    public static class Nulls
    {
        private static void Take([NotNull] string value) { }
        private static string Get() => "";
        public static void Run(string? maybe)
        {
            Take(null);
            Take(maybe);
            Take(Get());
            Take("x");
        }
    }
}
