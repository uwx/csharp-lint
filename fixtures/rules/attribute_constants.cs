// rules: CA5363
// An attribute argument that is a constant of the project itself.
namespace System.Web.Mvc
{
    public class Controller { }
    public class ValidateInputAttribute : System.Attribute { public ValidateInputAttribute(bool enable) { } }
}

public class Home : System.Web.Mvc.Controller
{
    private const bool Check = false;
    private const bool Keep = !Check;

    [System.Web.Mvc.ValidateInput(Check)]
    public string Open() => ""; //~ CA5363

    [System.Web.Mvc.ValidateInput(Keep)]
    public string Closed() => "";
}
