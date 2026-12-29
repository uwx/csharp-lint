// rules: Mvc.TemplateNotResolved Mvc.ViewComponentNotResolved Mvc.ViewComponentViewNotResolved ResourceNotResolved RouteTemplates.AmbiguousMatchingConstraintConstructor RouteTemplates.SymbolNotResolved
using System;
using System.ComponentModel;
using System.ComponentModel.DataAnnotations;
using Microsoft.AspNetCore.Mvc;
using Microsoft.AspNetCore.Routing;

namespace Microsoft.AspNetCore.Mvc
{
    public interface IActionResult { }
    public abstract class ControllerBase { public IActionResult ViewComponent(string viewComponentName) => null; }
    public abstract class Controller : ControllerBase { }
    public abstract class ViewComponent { }
    [AttributeUsage(AttributeTargets.Class)] public class ViewComponentAttribute : Attribute { public string Name { get; set; } }
    [AttributeUsage(AttributeTargets.All, AllowMultiple = true)] public class HttpGetAttribute : Attribute { public HttpGetAttribute(string template) { } }
}
namespace Microsoft.AspNetCore.Routing
{
    public interface IRouteConstraint { }
    public class RouteValueDictionary { }
    public enum RouteDirection { IncomingRequest }
}
namespace System.ComponentModel
{
    public class ComponentResourceManager { public void ApplyResources(object value, string objectName) { } }
}
namespace System.ComponentModel.DataAnnotations
{
    public class UIHintAttribute : Attribute { public UIHintAttribute(string uiHint) { } }
}

namespace F2
{
    public class CustomRouteConstraint : IRouteConstraint
    {
        public CustomRouteConstraint(string a, int b) { }
        public CustomRouteConstraint(int b, string a) { }
    }
    public class FoundViewComponent : ViewComponent { }
    public class HomeController : Controller
    {
        [HttpGet("{controller=Missing}/{action=Nope}")] public IActionResult A() => null; //~ RouteTemplates.SymbolNotResolved
        [HttpGet("e/{id:custom(1,2)}")] public IActionResult B(string id) => null; //~ RouteTemplates.AmbiguousMatchingConstraintConstructor
        public IActionResult C() => ViewComponent("Missing"); //~ Mvc.ViewComponentNotResolved
        public IActionResult D() => ViewComponent("Found"); //~ Mvc.ViewComponentViewNotResolved
    }
    public class Model
    {
        [UIHint("Missing")] public string A { get; set; } = ""; //~ Mvc.TemplateNotResolved
    }
    public class Form1
    {
        private readonly ComponentResourceManager resources = new ComponentResourceManager();
        public void Init() { resources.ApplyResources(this, "Form1"); } //~ ResourceNotResolved
    }
}
