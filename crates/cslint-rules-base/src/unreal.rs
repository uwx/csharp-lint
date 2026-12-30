//! ReSharper's checks of Unreal Build System files (`.Build.cs` and `.Target.cs`).
use cslint_lint::semantic::symbol::Const;
use cslint_lint::syntax::{Field, Kind, Node};
use cslint_lint::{Check, Ctx};
use rustc_hash::{FxHashMap, FxHashSet};
use serde_json::Value;
use std::cell::RefCell;
use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::rc::Rc;

pub const CHECKS: &[Check] =
    &[Check { ids: &["CSharpBuildCSInvalidModuleName", "CSharpMissingPluginDependency"], kinds: &[Kind::CompilationUnit], run: dependencies }];

/// Module collections whose string literals name other modules.
const COLLECTIONS: &[&str] = &[
    "PublicDependencyModuleNames",
    "PrivateDependencyModuleNames",
    "PublicIncludePathModuleNames",
    "PrivateIncludePathModuleNames",
    "DynamicallyLoadedModuleNames",
    "ExtraModuleNames",
];

/// Unreal Engine modules that come with the engine rather than the project.
const ENGINE_MODULES: &[&str] = &[
    "AIModule",
    "AVCodecsCore",
    "AVCodecsCoreRHI",
    "AVEncoder",
    "Analytics",
    "AnalyticsET",
    "AnimationCore",
    "AnimGraphRuntime",
    "Animator",
    "ApplicationCore",
    "AssetRegistry",
    "AssetTools",
    "AudioAnalyzer",
    "AudioCapture",
    "AudioCaptureCore",
    "AudioEditor",
    "AudioExtensions",
    "AudioLinkCore",
    "AudioLinkEngine",
    "AudioMixer",
    "AudioMixerCore",
    "AudioPlatformConfiguration",
    "AudioSynesthesia",
    "AudioSynesthesiaCore",
    "AugmentedReality",
    "BlueprintGraph",
    "BuildSettings",
    "Chaos",
    "ChaosCloth",
    "ChaosClothAsset",
    "ChaosClothAssetEngine",
    "ChaosCore",
    "ChaosSolverEngine",
    "ChaosVehicles",
    "ChaosVehiclesCore",
    "ChaosVehiclesEngine",
    "ClothingSystemRuntimeCommon",
    "ClothingSystemRuntimeInterface",
    "ClothingSystemRuntimeNv",
    "ContentBrowser",
    "ContentBrowserData",
    "Core",
    "CoreOnline",
    "CoreUObject",
    "CrashReportCore",
    "CsvProfiler",
    "DataLayerEditor",
    "DesktopPlatform",
    "DetailCustomizations",
    "DeveloperSettings",
    "DeveloperToolSettings",
    "Documentation",
    "DocumentationBlueprint",
    "EditorFramework",
    "EditorInteractiveToolsFramework",
    "EditorStyle",
    "EditorSubsystem",
    "EditorWidgets",
    "Engine",
    "EngineMessages",
    "EngineSettings",
    "EnhancedInput",
    "EyeTracker",
    "FieldSystemCore",
    "FieldSystemEngine",
    "FunctionalTesting",
    "GameplayCameras",
    "GameplayDebugger",
    "GameplayMediaEncoder",
    "GameplayTags",
    "GameplayTasks",
    "GameplayTasksEditor",
    "GeometryCollectionCore",
    "GeometryCollectionEngine",
    "GeometryCollectionSimulationCore",
    "GeometryCore",
    "GraphEditor",
    "HeadMountedDisplay",
    "Http",
    "ImageCore",
    "ImageWrapper",
    "InputCore",
    "InputDevice",
    "InstallBundleManager",
    "InteractiveToolsFramework",
    "Json",
    "JsonUtilities",
    "Kismet",
    "KismetCompiler",
    "KismetWidgets",
    "Landscape",
    "LandscapeEditor",
    "LauncherPlatform",
    "LevelEditor",
    "LevelSequence",
    "MaterialEditor",
    "MaterialShaderQualitySettings",
    "MaterialUtilities",
    "Media",
    "MediaAssets",
    "MediaUtils",
    "MeshConversion",
    "MeshDescription",
    "MeshUtilities",
    "MeshUtilitiesCommon",
    "MessageLog",
    "Messaging",
    "MessagingCommon",
    "MoviePlayer",
    "MovieScene",
    "MovieSceneCapture",
    "MovieSceneTracks",
    "MRMesh",
    "NavigationSystem",
    "Networking",
    "NetworkReplayStreaming",
    "NonRealtimeAudioRenderer",
    "NullSourceCodeAccess",
    "OnlineSubsystem",
    "OnlineSubsystemNull",
    "OnlineSubsystemUtils",
    "OpenXR",
    "PacketHandler",
    "PakFile",
    "PerfCounters",
    "Persona",
    "PhysicsCore",
    "PlacementMode",
    "PreLoadScreen",
    "ProfilerMessages",
    "Projects",
    "PropertyEditor",
    "PropertyPath",
    "RenderCore",
    "RHI",
    "RigVM",
    "SandboxFile",
    "Sequencer",
    "SequencerCore",
    "SequencerWidgets",
    "Serialization",
    "SessionMessages",
    "SessionServices",
    "SignalProcessing",
    "SkeletalMeshUtilitiesCommon",
    "Slate",
    "SlateCore",
    "SlateNullRenderer",
    "SlateRHIRenderer",
    "Sockets",
    "SoundFieldRendering",
    "SourceCodeAccess",
    "SourceControl",
    "SourceControlWindows",
    "StaticMeshDescription",
    "StructViewer",
    "SwarmInterface",
    "SynthBenchmark",
    "Synthesis",
    "TargetDeviceServices",
    "TargetPlatform",
    "TargetPlatformSettings",
    "TargetedDeviceManager",
    "TimeManagement",
    "ToolMenus",
    "ToolWidgets",
    "TraceLog",
    "UMG",
    "UniversalObjectLocator",
    "UnrealEd",
    "UnrealEdMessages",
    "WebSockets",
    "WorkspaceMenuStructure",
    "XRBase",
];

#[derive(Default)]
struct UnrealProject {
    /// Modules declared by `.Build.cs` files or descriptors.
    modules: FxHashSet<String>,
    /// Modules that belong to a plugin, mapped to the plugin name.
    plugins: FxHashMap<String, String>,
}

thread_local! {
    static CACHE: RefCell<HashMap<PathBuf, Rc<UnrealProject>>> = RefCell::new(HashMap::new());
}

fn is_unreal_build_file(path: &Path) -> bool {
    path.file_name().and_then(|n| n.to_str()).is_some_and(|name| {
        let lower = name.to_ascii_lowercase();
        lower.ends_with(".build.cs") || lower.ends_with(".target.cs")
    })
}

fn has_uproject(dir: &Path) -> bool {
    std::fs::read_dir(dir)
        .ok()
        .is_some_and(|entries| entries.flatten().any(|e| e.path().is_file() && e.path().extension().is_some_and(|ext| ext.eq_ignore_ascii_case("uproject"))))
}

fn project_root<'a>(ctx: &Ctx<'a, '_>) -> PathBuf {
    if let Some(dir) = ctx.file.path.ancestors().skip(1).find(|dir| has_uproject(dir)) {
        return dir.to_path_buf();
    }
    if let Some(dir) = ctx.project.info.dir.ancestors().find(|dir| has_uproject(dir)) {
        return dir.to_path_buf();
    }
    ctx.project.info.dir.clone()
}

fn unreal_project<'a>(ctx: &Ctx<'a, '_>) -> Rc<UnrealProject> {
    let root = project_root(ctx);
    if let Some(found) = CACHE.with(|cache| cache.borrow().get(&root).cloned()) {
        return found;
    }
    let mut project = UnrealProject::default();
    collect(&root, &mut project, 0);
    let project = Rc::new(project);
    CACHE.with(|cache| cache.borrow_mut().insert(root, project.clone()));
    project
}

fn collect(dir: &Path, project: &mut UnrealProject, depth: usize) {
    if depth > 16 {
        return;
    }
    let Ok(entries) = std::fs::read_dir(dir) else { return };
    for entry in entries.flatten() {
        let path = entry.path();
        let Some(name) = path.file_name().and_then(|n| n.to_str()) else { continue };
        if path.is_dir() {
            if matches!(name, "Intermediate" | "Binaries" | "Saved" | "DerivedDataCache" | "obj" | "bin" | "node_modules" | ".git" | ".vs") {
                continue;
            }
            collect(&path, project, depth + 1);
            continue;
        }
        let lower = name.to_ascii_lowercase();
        if lower.ends_with(".build.cs") {
            project.modules.insert(name[..name.len() - ".build.cs".len()].to_string());
        } else if lower.ends_with(".uplugin") {
            let Some(json) = read_json(&path) else { continue };
            let plugin = path.file_stem().and_then(|s| s.to_str()).unwrap_or("").to_string();
            for module in module_names(&json) {
                project.plugins.insert(module.clone(), plugin.clone());
                project.modules.insert(module);
            }
        } else if lower.ends_with(".uproject") {
            let Some(json) = read_json(&path) else { continue };
            project.modules.extend(module_names(&json));
        }
    }
}

fn read_json(path: &Path) -> Option<Value> {
    let text = std::fs::read_to_string(path).ok()?;
    serde_json::from_str(&text).ok()
}

fn module_names(json: &Value) -> Vec<String> {
    json.get("Modules").and_then(Value::as_array).into_iter().flatten().filter_map(|m| m.get("Name").and_then(Value::as_str).map(str::to_string)).collect()
}

fn plugin_names(json: &Value) -> Vec<String> {
    json.get("Plugins")
        .and_then(Value::as_array)
        .into_iter()
        .flatten()
        .filter_map(|p| p.as_str().map(str::to_string).or_else(|| p.get("Name").and_then(Value::as_str).map(str::to_string)))
        .collect()
}

/// The nearest `.uproject` or `.uplugin` file above a source file.
fn current_descriptor(file: &Path) -> Option<(PathBuf, Value, Option<String>)> {
    for dir in file.ancestors().skip(1) {
        let Ok(entries) = std::fs::read_dir(dir) else { continue };
        let mut found: Vec<PathBuf> = entries
            .flatten()
            .map(|e| e.path())
            .filter(|p| {
                p.is_file() && p.extension().and_then(|e| e.to_str()).is_some_and(|e| e.eq_ignore_ascii_case("uproject") || e.eq_ignore_ascii_case("uplugin"))
            })
            .collect();
        found.sort();
        let Some(path) = found.into_iter().next() else { continue };
        let json = read_json(&path)?;
        let own = path
            .extension()
            .and_then(|e| e.to_str())
            .filter(|e| e.eq_ignore_ascii_case("uplugin"))
            .and_then(|_| path.file_stem().and_then(|s| s.to_str()).map(str::to_string));
        return Some((path, json, own));
    }
    None
}

/// String literals in an `Add` or `AddRange` call on a module collection.
fn dependency_literals<'a>(call: Node<'a>) -> Vec<Node<'a>> {
    let Some(callee) = call.expr().filter(|e| e.is(Kind::MemberAccessExpression)) else { return Vec::new() };
    let Some(method) = callee.name().map(Node::text) else { return Vec::new() };
    if !matches!(method, "Add" | "AddRange") {
        return Vec::new();
    }
    let Some(receiver) = callee.expr() else { return Vec::new() };
    let collection = if receiver.is(Kind::Identifier) {
        receiver.text()
    } else if receiver.is(Kind::MemberAccessExpression) {
        receiver.name().map_or("", Node::text)
    } else {
        return Vec::new();
    };
    if !COLLECTIONS.contains(&collection) {
        return Vec::new();
    }
    let mut args = call.args();
    let Some(arg) = args.next().and_then(Node::expr) else { return Vec::new() };
    if args.next().is_some() {
        return Vec::new();
    }
    if method == "Add" {
        let expr = arg.unparen();
        return if expr.kind().is_string_literal() { vec![expr] } else { Vec::new() };
    }
    let arg = arg.unparen();
    let container = match arg.kind() {
        Kind::ArrayCreationExpression | Kind::ImplicitArrayCreationExpression => arg.child(Field::Initializer),
        Kind::CollectionExpression | Kind::InitializerExpression => Some(arg),
        _ => None,
    };
    let Some(container) = container else { return Vec::new() };
    container
        .named()
        .filter_map(|n| {
            let expr = n.expr().unwrap_or(n).unparen();
            expr.kind().is_string_literal().then_some(expr)
        })
        .collect()
}

fn dependencies<'a>(ctx: &mut Ctx<'a, '_>, root: Node<'a>) {
    if !is_unreal_build_file(&ctx.file.path) {
        return;
    }
    let project = unreal_project(ctx);
    let descriptor = current_descriptor(&ctx.file.path);
    for call in root.walk().filter(|n| n.is(Kind::InvocationExpression)) {
        for literal in dependency_literals(call) {
            let Some(name) = ctx.model.constant(literal).and_then(Const::as_str).filter(|s| !s.is_empty()) else { continue };
            let known = project.modules.contains(name) || ENGINE_MODULES.contains(&name) || project.plugins.contains_key(name);
            if !known {
                ctx.report("CSharpBuildCSInvalidModuleName", literal, format!("There is no Unreal module called `{name}`"));
                continue;
            }
            let Some(plugin) = project.plugins.get(name) else { continue };
            let Some((path, json, own)) = &descriptor else { continue };
            let declared = plugin_names(json).iter().any(|p| p.eq_ignore_ascii_case(plugin));
            let own_plugin = own.as_deref().is_some_and(|o| o.eq_ignore_ascii_case(plugin));
            if !declared && !own_plugin {
                let file = path.file_name().and_then(|n| n.to_str()).unwrap_or("project file");
                ctx.report("CSharpMissingPluginDependency", literal, format!("The plugin `{plugin}` that owns `{name}` is not a dependency in `{file}`"));
            }
        }
    }
}
