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
    [HttpGet("a/{id}")] public string A1(int id) => ""; //~ RouteTemplates.ActionRoutePrefixCanBeExtractedToControllerRoute RouteTemplates.ParameterConstraintCanBeSpecified
    [HttpGet("a/{id:int}")] public string A2(int id) => ""; //~ RouteTemplates.ActionRoutePrefixCanBeExtractedToControllerRoute
    [HttpGet("a/{id:int}")] public string A3(string id) => ""; //~ RouteTemplates.ActionRoutePrefixCanBeExtractedToControllerRoute
    [HttpGet("a/{id}")] public string A4() => ""; //~ RouteTemplates.ActionRoutePrefixCanBeExtractedToControllerRoute RouteTemplates.RouteParameterIsNotPassedToMethod
    [HttpGet("a")] public string A5(int id) => ""; //~ RouteTemplates.ActionRoutePrefixCanBeExtractedToControllerRoute
    [HttpGet("a/{id}/{id}")] public string A6(int id) => ""; //~ RouteTemplates.ActionRoutePrefixCanBeExtractedToControllerRoute RouteTemplates.ParameterConstraintCanBeSpecified
    [HttpGet("a/{id?}/b")] public string A7(int id) => ""; //~ RouteTemplates.ActionRoutePrefixCanBeExtractedToControllerRoute RouteTemplates.ParameterConstraintCanBeSpecified
    [HttpGet("a/{id?}")] public string A8(int id) => ""; //~ RouteTemplates.ActionRoutePrefixCanBeExtractedToControllerRoute RouteTemplates.ParameterConstraintCanBeSpecified
    [HttpGet("a/{id:foo}")] public string A9(int id) => ""; //~ RouteTemplates.ActionRoutePrefixCanBeExtractedToControllerRoute RouteTemplates.ParameterConstraintCanBeSpecified RouteTemplates.RouteParameterConstraintNotResolved
    [HttpGet("a/{id")] public string B1(int id) => ""; //~ RouteTemplates.ActionRoutePrefixCanBeExtractedToControllerRoute RouteTemplates.ParameterConstraintCanBeSpecified RouteTemplates.SyntaxError
    [HttpGet("a/{id}}")] public string B2(int id) => ""; //~ RouteTemplates.ActionRoutePrefixCanBeExtractedToControllerRoute RouteTemplates.ParameterConstraintCanBeSpecified RouteTemplates.SyntaxError
    [HttpGet("a/{id:min(x)}")] public string B3(int id) => ""; //~ RouteTemplates.ActionRoutePrefixCanBeExtractedToControllerRoute RouteTemplates.ConstraintArgumentCannotBeConverted
    [HttpGet("a/{id:min(1)}")] public string B4(int id) => ""; //~ RouteTemplates.ActionRoutePrefixCanBeExtractedToControllerRoute
    [HttpGet("a/{id:range(1)}")] public string B5(int id) => ""; //~ RouteTemplates.ActionRoutePrefixCanBeExtractedToControllerRoute RouteTemplates.MatchingConstraintConstructorNotResolved
    [HttpGet("a/{id:length(1,2,3)}")] public string B6(string id) => ""; //~ RouteTemplates.ActionRoutePrefixCanBeExtractedToControllerRoute RouteTemplates.MatchingConstraintConstructorNotResolved
    [HttpGet("a/[foo]")] public string B7() => ""; //~ RouteTemplates.ActionRoutePrefixCanBeExtractedToControllerRoute RouteTemplates.RouteTokenNotResolved
    [HttpGet("a/[action]")] public string B8() => ""; //~ RouteTemplates.ActionRoutePrefixCanBeExtractedToControllerRoute
    [HttpGet("a/{f}.{ext?}")] public string B9(string f, string ext) => ""; //~ RouteTemplates.ActionRoutePrefixCanBeExtractedToControllerRoute RouteTemplates.OptionalParameterCanBePrecededOnlyBySinglePeriod
    [HttpGet("a/{f}-{ext?}")] public string C1(string f, string ext) => ""; //~ RouteTemplates.ActionRoutePrefixCanBeExtractedToControllerRoute RouteTemplates.OptionalParameterCanBePrecededOnlyBySinglePeriod
    [HttpGet("a/{ext?}.x")] public string C2(string ext) => ""; //~ RouteTemplates.ActionRoutePrefixCanBeExtractedToControllerRoute RouteTemplates.OptionalParameterMustBeAtTheEndOfSegment
    [HttpGet("a/{*p}/b")] public string C3(string p) => ""; //~ RouteTemplates.ActionRoutePrefixCanBeExtractedToControllerRoute RouteTemplates.SyntaxError
    [HttpGet("a/{*p}")] public string C4(string p) => ""; //~ RouteTemplates.ActionRoutePrefixCanBeExtractedToControllerRoute
    [HttpGet("a/{id=1}")] public string C5(int id) => ""; //~ RouteTemplates.ActionRoutePrefixCanBeExtractedToControllerRoute RouteTemplates.ParameterConstraintCanBeSpecified
    [HttpGet("a/{id:guid}")] public string C6(int id) => ""; //~ RouteTemplates.ActionRoutePrefixCanBeExtractedToControllerRoute
    [HttpGet("a/{id:guid}")] public string C7(Guid id) => ""; //~ RouteTemplates.ActionRoutePrefixCanBeExtractedToControllerRoute
    [HttpGet("a/{id:bool}")] public string C8(long id) => ""; //~ RouteTemplates.ActionRoutePrefixCanBeExtractedToControllerRoute
    [HttpGet("a/{id}")] public string C9(Guid id, CancellationToken t) => ""; //~ RouteTemplates.ActionRoutePrefixCanBeExtractedToControllerRoute RouteTemplates.ParameterConstraintCanBeSpecified
    [HttpGet("a/{id}")] public string D1([FromRoute(Name = "id")] int x) => ""; //~ RouteTemplates.ActionRoutePrefixCanBeExtractedToControllerRoute RouteTemplates.RouteParameterIsNotPassedToMethod
    [HttpGet("a/{id}")] public string D2([FromQuery] int x) => ""; //~ RouteTemplates.ActionRoutePrefixCanBeExtractedToControllerRoute RouteTemplates.RouteParameterIsNotPassedToMethod
    [HttpGet("a//b")] public string D3() => ""; //~ RouteTemplates.ActionRoutePrefixCanBeExtractedToControllerRoute RouteTemplates.SyntaxError
    [HttpGet("~/a/{Id}")] public string D4(int id) => ""; //~ RouteTemplates.ParameterConstraintCanBeSpecified
    [HttpGet("a/{id:int:min(1)}")] public string D5(int id) => ""; //~ RouteTemplates.ActionRoutePrefixCanBeExtractedToControllerRoute
    [HttpGet("a/{id:regex(^\\d+$)}")] public string D6(string id) => ""; //~ RouteTemplates.ActionRoutePrefixCanBeExtractedToControllerRoute
    [HttpGet("a/{id:datetime}")] public string D7(DateTime id) => ""; //~ RouteTemplates.ActionRoutePrefixCanBeExtractedToControllerRoute
    [HttpGet("a/{id:alpha}")] public string D8(int id) => ""; //~ RouteTemplates.ActionRoutePrefixCanBeExtractedToControllerRoute RouteTemplates.ParameterConstraintCanBeSpecified
    [HttpGet("a/{}")] public string D9() => ""; //~ RouteTemplates.ActionRoutePrefixCanBeExtractedToControllerRoute RouteTemplates.SyntaxError
    [HttpGet("/a?b")] public string E1() => ""; //~ RouteTemplates.SyntaxError
    [HttpGet("a/{id:int?}")] public string E2(int? id) => ""; //~ RouteTemplates.ActionRoutePrefixCanBeExtractedToControllerRoute
    [HttpGet("a/{id:maxlength(2)}")] public string E3(int id) => ""; //~ RouteTemplates.ActionRoutePrefixCanBeExtractedToControllerRoute RouteTemplates.ParameterConstraintCanBeSpecified
    [HttpGet("a/{id:int}")] public string E4(object id) => ""; //~ RouteTemplates.ActionRoutePrefixCanBeExtractedToControllerRoute
}
[Route("x/{tenant}/bb")] //~ RouteTemplates.ControllerRouteParameterIsNotPassedToMethods
public class BbController : ControllerBase
{
    [HttpGet("a")] public string A1() => ""; //~ RouteTemplates.MethodMissingRouteParameters
    [HttpGet("b")] public string A2(string tenant) => "";
    [HttpGet("c")] public string A3() => ""; //~ RouteTemplates.MethodMissingRouteParameters
}
[Route("x/{t}")] public class CcController : ControllerBase { [HttpGet("a")] public string A1() => ""; [HttpGet("b")] public string A2() => ""; } //~ RouteTemplates.ControllerRouteParameterIsNotPassedToMethods RouteTemplates.MethodMissingRouteParameters
public class DdController : Controller
{
    [Route("orders/list")] public IActionResult A1() => View(); [Route("orders/get")] public IActionResult A2() => View("Nope"); [Route("orders/x")] public IActionResult A3() => RedirectToAction("Missing"); [Route("orders/y")] public IActionResult A4() => RedirectToAction("A1", "Zz"); public IActionResult A5() => PartialView("P"); public IActionResult A6() => RedirectToAction("A1"); public IActionResult A9() => RedirectToAction("A1", "Dd", new { area = "Q" }); //~ Mvc.ActionNotResolved Mvc.AreaNotResolved Mvc.ControllerNotResolved Mvc.PartialViewNotResolved Mvc.ViewNotResolved
}
public static class Mini
{
    public static void Map(WebApplication app)
    {
        app.MapGet("/a/{id}", (int id) => "x"); app.MapGet("/b/{id}", () => "x"); app.MapGet("/c", (int id) => "x"); app.MapGet("/d/{id:int}", (string id) => "x"); app.MapGet("/e/{id", (int id) => "x"); app.MapGet("/f/{id}/{id}", (int id) => "x"); //~ RouteTemplates.DuplicatedParameter RouteTemplates.ParameterConstraintCanBeSpecified RouteTemplates.ParameterTypeCanBeMadeStricter RouteTemplates.RouteParameterIsNotPassedToMethod RouteTemplates.SyntaxError
        app.MapGet("/g/{id:foo}", (int id) => id); app.MapGet("/i/{id?}/a", (int? id) => id); app.MapGet("/j/{id}", H); app.MapPost("/k/{id:int}", (int id) => id); app.MapGet("/l/{id:guid}", (int id) => id); app.MapGet("/n/{id}", ([FromRoute(Name = "id")] int z) => z); app.MapGet("/o/{id:max(x)}", (int id) => id); //~ RouteTemplates.ConstraintArgumentCannotBeConverted RouteTemplates.ParameterConstraintCanBeSpecified RouteTemplates.ParameterTypeAndConstraintsMismatch RouteTemplates.RouteParameterConstraintNotResolved RouteTemplates.RouteParameterIsNotPassedToMethod
    }
    private static string H(string idd) => idd;
}
}
