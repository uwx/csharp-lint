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
        public void Do() { } //~ CommandInvasionDeclaration.Global
    }

    public class GetQuery
    {
        public void Read() { } //~ QueryInvasionDeclaration.Global
    }

    public class CreateCommandHandler
    {
        public void Handle(CreateCommand command, GetQuery query)
        {
            command.Do();
            query.Read(); //~ QueryInvasionUsage.Global
        }
    }

    public class GetQueryHandler
    {
        public void Handle(GetQuery query, CreateCommand command)
        {
            query.Read();
            command.Do(); //~ CommandInvasionUsage.Global
        }
    }

    public class Shared
    {
        public static void Helper() { } //~ BothContextCallDeclaration.Global
    }

    public class UseCommand
    {
        public void Run()
        {
            Shared.Helper(); //~ BothContextCallUsage.Global
        }
    }

    public class UseQuery
    {
        public void Run()
        {
            Shared.Helper(); //~ BothContextCallUsage.Global
        }
    }

    [CqrsCommand, CqrsQuery] public class Both { } //~ ConflictCqrsAttribute
    [CqrsCommand] public class WrongQuery { } //~ MultipleCqrsEntity
    [CqrsCommand] public class RedundantCommand { } //~ RedundantCqrsAttribute
    [Command] public class OldCommand { } //~ RedundantCqrsAttribute
    [CqrsQuery] public class GetData { } //~ CqrsNamingRecommendation
    [CqrsCommand, CqrsExcludeFromAnalysis] public class ExcludedThing { }

    public interface ICommand { }
    public class ConfusedQuery : ICommand { } //~ MultipleCqrsEntity
}
