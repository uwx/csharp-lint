// rules: BothContextCallDeclaration.Global BothContextCallUsage.Global CommandInvasionDeclaration.Global CommandInvasionUsage.Global ConflictCqrsAttribute CqrsNamingRecommendation MultipleCqrsEntity QueryInvasionDeclaration.Global QueryInvasionUsage.Global RedundantCqrsAttribute
using System;
using JetBrains.Annotations;

namespace JetBrains.Annotations
{
    [AttributeUsage(AttributeTargets.All)] public sealed class CqrsCommandAttribute : Attribute;
    [AttributeUsage(AttributeTargets.All)] public sealed class CqrsQueryAttribute : Attribute;
    [AttributeUsage(AttributeTargets.All)] public sealed class CqrsCommandHandlerAttribute : Attribute;
    [AttributeUsage(AttributeTargets.All)] public sealed class CqrsQueryHandlerAttribute : Attribute;
    [AttributeUsage(AttributeTargets.All)] public sealed class CqrsExcludeFromAnalysisAttribute : Attribute;
    [AttributeUsage(AttributeTargets.All)] public sealed class CommandAttribute : Attribute;
    [AttributeUsage(AttributeTargets.All)] public sealed class QueryAttribute : Attribute;
    [AttributeUsage(AttributeTargets.All)] public sealed class CommandHandlerAttribute : Attribute;
    [AttributeUsage(AttributeTargets.All)] public sealed class QueryHandlerAttribute : Attribute;
    [AttributeUsage(AttributeTargets.All)] public sealed class NoCqrsAttribute : Attribute;
}

namespace T
{
    public class CreateCommand
    {
        public void Do() { }
    }

    public class GetQuery
    {
        public void Read() { }
    }

    public class CreateCommandHandler
    {
        public void Handle(CreateCommand command, GetQuery query)
        {
            command.Do();
            query.Read();
        }
    }

    public class GetQueryHandler
    {
        public void Handle(GetQuery query, CreateCommand command)
        {
            query.Read();
            command.Do();
        }
    }

    public class Shared
    {
        public static void Helper() { }
    }

    public class UseCommand
    {
        public void Run()
        {
            Shared.Helper();
        }
    }

    public class UseQuery
    {
        public void Run()
        {
            Shared.Helper();
        }
    }

    [CqrsCommand] public class Both { }
    [CqrsCommand] public class WrongQuery { }
    public class RedundantCommand { }
    public class OldCommand { }
    [CqrsQuery] public class GetData { }
    [CqrsCommand, CqrsExcludeFromAnalysis] public class ExcludedThing { }

    public interface ICommand { }
    public class ConfusedQuery : ICommand { }
}
