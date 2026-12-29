// rules: CSharpBuildCSInvalidModuleName CSharpMissingPluginDependency
using System.Collections.Generic;

public class ModuleRules
{
    public List<string> PublicDependencyModuleNames = new List<string>();
    public List<string> PrivateDependencyModuleNames = new List<string>();
}

public class UnrealModulesModule : ModuleRules
{
    public UnrealModulesModule()
    {
        PublicDependencyModuleNames.AddRange(new[] { "Core", "CoreUObject", "GameplayTags", "GameplayTagz" }); //~ CSharpBuildCSInvalidModuleName
        PrivateDependencyModuleNames.Add("MissingModule"); //~ CSharpBuildCSInvalidModuleName
        PrivateDependencyModuleNames.Add("EnabledPluginModule");
        PrivateDependencyModuleNames.Add("MissingPluginModule"); //~ CSharpMissingPluginDependency
    }
}
