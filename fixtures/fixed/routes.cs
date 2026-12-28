// rules: Mvc.ActionNotResolved Mvc.AreaNotResolved Mvc.ControllerNotResolved Mvc.PartialViewNotResolved Mvc.ViewNotResolved RouteTemplates.ActionRoutePrefixCanBeExtractedToControllerRoute RouteTemplates.ConstraintArgumentCannotBeConverted RouteTemplates.ControllerRouteParameterIsNotPassedToMethods RouteTemplates.DuplicatedParameter RouteTemplates.MatchingConstraintConstructorNotResolved RouteTemplates.MethodMissingRouteParameters RouteTemplates.OptionalParameterCanBePrecededOnlyBySinglePeriod RouteTemplates.OptionalParameterMustBeAtTheEndOfSegment RouteTemplates.ParameterConstraintCanBeSpecified RouteTemplates.ParameterTypeAndConstraintsMismatch RouteTemplates.ParameterTypeCanBeMadeStricter RouteTemplates.RouteParameterConstraintNotResolved RouteTemplates.RouteParameterIsNotPassedToMethod RouteTemplates.RouteTokenNotResolved RouteTemplates.SyntaxError
using System;
using System.Threading;
using Microsoft.AspNetCore.Builder;
using Microsoft.AspNetCore.Mvc;

namespace Microsoft.AspNetCore.Mvc
{
    public interface IActionResult { } public class ViewResult : IActionResult { }
    public abstract class ControllerBase { public IActionResult RedirectToAction(string actionName) => null; public IActionResult RedirectToAction(string actionName, string controllerName) => null; public IActionResult RedirectToAction(string actionName, string controllerName, object routeValues) => null; public IActionResult Content(string content) => null; }
    public abstract class Controller : ControllerBase { public ViewResult View() => null; public ViewResult View(string viewName) => null; public ViewResult PartialView(string viewName) => null; }
    [AttributeUsage(AttributeTargets.All, AllowMultiple = true)] public class RouteAttribute : Attribute { public RouteAttribute(string template) { } }
    [AttributeUsage(AttributeTargets.All, AllowMultiple = true)] public class HttpGetAttribute : Attribute { public HttpGetAttribute(string template) { } }
    public class FromRouteAttribute : Attribute { public string Name { get; set; } } public class FromQueryAttribute : Attribute { }
}
namespace Microsoft.AspNetCore.Builder
{
    public class WebApplication { }
    public static class EndpointRouteBuilderExtensions { public static void MapGet(this WebApplication app, string pattern, Delegate handler) { } public static void MapPost(this WebApplication app, string pattern, Delegate handler) { } }
}

namespace F1
{

[Route("api/[controller]")]
public class AaController : ControllerBase
{
    [HttpGet("a/{id}")] public string A1(int id) => "";
    [HttpGet("a/{id:int}")] public string A2(int id) => "";
    [HttpGet("a/{id:int}")] public string A3(string id) => "";
    [HttpGet("a/{id}")] public string A4() => "";
    [HttpGet("a")] public string A5(int id) => "";
    [HttpGet("a/{id}/{id}")] public string A6(int id) => "";
    [HttpGet("a/{id?}/b")] public string A7(int id) => "";
    [HttpGet("a/{id?}")] public string A8(int id) => "";
    [HttpGet("a/{id:foo}")] public string A9(int id) => "";
    [HttpGet("a/{id")] public string B1(int id) => "";
    [HttpGet("a/{id}}")] public string B2(int id) => "";
    [HttpGet("a/{id:min(x)}")] public string B3(int id) => "";
    [HttpGet("a/{id:min(1)}")] public string B4(int id) => "";
    [HttpGet("a/{id:range(1)}")] public string B5(int id) => "";
    [HttpGet("a/{id:length(1,2,3)}")] public string B6(string id) => "";
    [HttpGet("a/[foo]")] public string B7() => "";
    [HttpGet("a/[action]")] public string B8() => "";
    [HttpGet("a/{f}.{ext?}")] public string B9(string f, string ext) => "";
    [HttpGet("a/{f}-{ext?}")] public string C1(string f, string ext) => "";
    [HttpGet("a/{ext?}.x")] public string C2(string ext) => "";
    [HttpGet("a/{*p}/b")] public string C3(string p) => "";
    [HttpGet("a/{*p}")] public string C4(string p) => "";
    [HttpGet("a/{id=1}")] public string C5(int id) => "";
    [HttpGet("a/{id:guid}")] public string C6(int id) => "";
    [HttpGet("a/{id:guid}")] public string C7(Guid id) => "";
    [HttpGet("a/{id:bool}")] public string C8(long id) => "";
    [HttpGet("a/{id}")] public string C9(Guid id, CancellationToken t) => "";
    [HttpGet("a/{id}")] public string D1([FromRoute(Name = "id")] int x) => "";
    [HttpGet("a/{id}")] public string D2([FromQuery] int x) => "";
    [HttpGet("a//b")] public string D3() => "";
    [HttpGet("~/a/{Id}")] public string D4(int id) => "";
    [HttpGet("a/{id:int:min(1)}")] public string D5(int id) => "";
    [HttpGet("a/{id:regex(^\\d+$)}")] public string D6(string id) => "";
    [HttpGet("a/{id:datetime}")] public string D7(DateTime id) => "";
    [HttpGet("a/{id:alpha}")] public string D8(int id) => "";
    [HttpGet("a/{}")] public string D9() => "";
    [HttpGet("/a?b")] public string E1() => "";
    [HttpGet("a/{id:int?}")] public string E2(int? id) => "";
    [HttpGet("a/{id:maxlength(2)}")] public string E3(int id) => "";
    [HttpGet("a/{id:int}")] public string E4(object id) => "";
}
[Route("x/{tenant}/bb")]
public class BbController : ControllerBase
{
    [HttpGet("a")] public string A1() => "";
    [HttpGet("b")] public string A2(string tenant) => "";
    [HttpGet("c")] public string A3() => "";
}
[Route("x/{t}")] public class CcController : ControllerBase { [HttpGet("a")] public string A1() => ""; [HttpGet("b")] public string A2() => ""; }
public class DdController : Controller
{
    [Route("orders/list")] public IActionResult A1() => View(); [Route("orders/get")] public IActionResult A2() => View("Nope"); [Route("orders/x")] public IActionResult A3() => RedirectToAction("Missing"); [Route("orders/y")] public IActionResult A4() => RedirectToAction("A1", "Zz"); public IActionResult A5() => PartialView("P"); public IActionResult A6() => RedirectToAction("A1"); public IActionResult A9() => RedirectToAction("A1", "Dd", new { area = "Q" });
}
public static class Mini
{
    public static void Map(WebApplication app)
    {
        app.MapGet("/a/{id}", (int id) => "x"); app.MapGet("/b/{id}", () => "x"); app.MapGet("/c", (int id) => "x"); app.MapGet("/d/{id:int}", (string id) => "x"); app.MapGet("/e/{id", (int id) => "x"); app.MapGet("/f/{id}/{id}", (int id) => "x");
        app.MapGet("/g/{id:foo}", (int id) => id); app.MapGet("/i/{id?}/a", (int? id) => id); app.MapGet("/j/{id}", H); app.MapPost("/k/{id:int}", (int id) => id); app.MapGet("/l/{id:guid}", (int id) => id); app.MapGet("/n/{id}", ([FromRoute(Name = "id")] int z) => z); app.MapGet("/o/{id:max(x)}", (int id) => id);
    }
    private static string H(string idd) => idd;
}
}
