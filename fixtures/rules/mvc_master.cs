// rules: Mvc.MasterpageNotResolved
using System;

namespace System.Web.Mvc
{
    public class ActionResult { }
    public class ViewResult : ActionResult { }
    public class Controller
    {
        public ViewResult View() => null;
        public ViewResult View(string viewName) => null;
        public ViewResult View(string viewName, string masterName) => null;
        public ViewResult View(string viewName, string masterName, object model) => null;
        public ViewResult PartialView(string viewName) => null;
    }
}
namespace JetBrains.Annotations
{
    [AttributeUsage(AttributeTargets.Parameter)] public sealed class AspMvcMasterAttribute : Attribute { }
}

namespace F9
{
    public static class Helpers
    {
        public static void Render(this System.Web.Mvc.Controller controller, [JetBrains.Annotations.AspMvcMaster] string layout) { }
    }
    public class HomeController : System.Web.Mvc.Controller
    {
        public System.Web.Mvc.ViewResult A() => View("Index", "Missing"); //~ Mvc.MasterpageNotResolved
        public System.Web.Mvc.ViewResult B() => View("Index", "~/Views/Shared/Missing.master"); //~ Mvc.MasterpageNotResolved
        public System.Web.Mvc.ViewResult C() => View(viewName: "Index", masterName: "Nope"); //~ Mvc.MasterpageNotResolved
        public System.Web.Mvc.ViewResult D() => View("Index", "");
        public System.Web.Mvc.ViewResult E() => View("Index");
        public System.Web.Mvc.ViewResult F(string master) => View("Index", master);
        public System.Web.Mvc.ViewResult G() => PartialView("Index");
        public void H() { this.Render("Missing"); } //~ Mvc.MasterpageNotResolved
        public void I(string layout) { this.Render(layout); }
    }
}
