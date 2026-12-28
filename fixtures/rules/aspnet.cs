// rules: ASP0003 ASP0004 ASP0005 ASP0006 ASP0007 ASP0008 ASP0009 ASP0010 ASP0011 ASP0012 ASP0013 ASP0014 ASP0015 ASP0016 ASP0017 ASP0018 ASP0019 ASP0020 ASP0022 ASP0023 ASP0024 ASP0025 ASP0026 ASP0028 BL0001 BL0002 BL0003 BL0004 BL0005 BL0006 BL0008 BL0009
using System;
using System.Collections.Generic;
using System.Net;
using System.Reflection;
using System.Threading.Tasks;
using Microsoft.AspNetCore.Authorization;
using Microsoft.AspNetCore.Builder;
using Microsoft.AspNetCore.Components;
using Microsoft.AspNetCore.Components.Rendering;
using Microsoft.AspNetCore.Components.RenderTree;
using Microsoft.AspNetCore.Hosting;
using Microsoft.AspNetCore.Http;
using Microsoft.AspNetCore.Mvc;
using Microsoft.AspNetCore.Routing;
using Microsoft.Extensions.Configuration;
using Microsoft.Extensions.DependencyInjection;
using Microsoft.Extensions.Hosting;
using Microsoft.Extensions.Logging;
namespace K1
{
    public class Startup { public void Configure(IApplicationBuilder a) { } }
    public class Cx { public string A { get; set; } }
    public class Pz { public string A { get; set; } public static bool TryParse(string s, out Pz p) { p = null; return true; } }
    public class Bz { public static ValueTask<Bz> BindAsync(HttpContext c) => default; }
    public class Bw { public static Task<Bw> BindAsync(HttpContext c) => null; }
    public class Bw2 { public static Bw2 BindAsync(HttpContext c, ParameterInfo p) => null; }
    public class Bw3 { public static ValueTask<string> BindAsync(HttpContext c) => default; }
    public class M
    {
        public void Handlers(WebApplication app, IEndpointRouteBuilder rb)
        {
            app.MapPost("/a1", ([Bind("A")] Cx c) => ""); //~ ASP0003
            app.MapPost("/a2", ([Bind] Cx c, [Bind("B")] Cx d) => ""); //~ ASP0003
            app.MapGet("/b1", () => new OkResult()); //~ ASP0004
            app.MapGet("/b2", IActionResult () => new OkObjectResult(1)); //~ ASP0004
            app.MapGet("/b3", () => { return new NotFoundResult(); }); //~ ASP0004
            app.MapGet("/b4", async () => { await Task.Yield(); return new OkResult(); }); //~ ASP0004
            app.MapGet("/b5", ActionResult<string> () => "a");
            app.MapGet("/b6", Act);
            app.MapGet("/b7", (int x) => x > 1 ? (IActionResult)new OkResult() : new NotFoundResult()); //~ ASP0004
            app.MapGet("/c1", () => Hello()); //~ ASP0005
            app.MapGet("/c2", () => { return Hello(); }); //~ ASP0005
            app.MapGet("/c3", [Authorize] () => Hello()); //~ ASP0005
            app.MapGet("/c4", Hello);
            app.MapGet("/d1/{id?}", (int id) => id); //~ ASP0007
            app.MapGet("/d2/{id?}", (int? id) => id);
            app.MapGet("/d3/{id}", (int? id) => id);
            app.MapGet("/d4/{id?}", (string id) => id);
            app.MapGet("/d5/{id?}/{b?}", (int id, int b) => id + b); //~ ASP0007
            app.MapGet("/d6/{id=1}", (int id) => id);
            app.MapGet("/d7/{id?}", ([FromRoute(Name = "id")] int q) => q);
            app.MapGet("/d8/{id?}", (int id = 1) => id);
            app.MapGet("/e1/{x}", () => ""); //~ ASP0018
            app.MapGet("/e2/{x}/{y}", (int x) => x); //~ ASP0018
            app.MapGet("/e3/{x:int}", (HttpContext c) => ""); //~ ASP0018
            app.MapGet("/e4/{x}", (string X) => X);
            app.MapGet("/f1/{c}", (Cx c) => ""); //~ ASP0020
            app.MapGet("/f2/{c}", (Pz c) => "");
            app.MapGet("/f3/{c}", (Cx[] c) => ""); //~ ASP0020
            app.MapGet("/f4/{c}", ([FromRoute] Cx c) => ""); //~ ASP0020
            app.MapGet("/f5/{c}", (List<int> c) => ""); //~ ASP0020
            app.MapGet("/g1", (Bz b) => ""); app.MapGet("/g2", (Bw b) => ""); app.MapGet("/g3", (Bw2 b) => ""); app.MapGet("/g4", (Bw3 b) => "");
            app.MapPost("/h1", ([FromBody] Cx a, [FromBody] Cx b) => ""); //~ ASP0024
            app.MapPost("/h2", ([FromBody] Cx a, [FromBody] Cx b, [FromBody] int c) => ""); //~ ASP0024
            app.MapGet("/i1", () => ""); app.MapGet("/i1", () => ""); //~ ASP0022
            app.MapGet("/i2/{a}", (int a) => a); app.MapGet("/i2/{b}", (int b) => b); //~ ASP0022
            app.MapGet("/i3", () => ""); app.MapPost("/i3", () => "");
            app.MapGet("/i4/{a:int}", (int a) => a); app.MapGet("/i4/{b}", (string b) => b);
            app.MapGet("/i5", () => ""); app.MapGet("/i5", () => "").WithName("x"); //~ ASP0022
            app.MapGet("/i6", () => ""); app.MapGet("/i6", () => "").RequireHost("a");
            app.MapGet("/i7", () => ""); app.Map("/i7", () => ""); //~ ASP0022
            if (app != null) { app.MapGet("/i8", () => ""); } else { app.MapGet("/i8", () => ""); }
            var g = app.MapGroup("/g"); g.MapGet("/i9", () => ""); app.MapGet("/i9", () => ""); g.MapGet("/i9", () => ""); //~ ASP0022
            app.MapGet("/i10", () => ""); app.MapGet("/I10", () => ""); app.MapGet("/i11/", () => ""); app.MapGet("/i11", () => ""); //~ ASP0022
            app.MapGet("{", () => ""); app.MapGet("/a//b", () => ""); app.MapGet("/{a}{b}", () => ""); app.MapGet("/{a/", () => ""); app.MapGet("/{*a}/b", () => ""); app.MapGet("~/a", () => ""); app.MapGet("/{a}/{a}", () => ""); app.MapGet("/a?b", () => ""); app.MapGet("/{}", () => ""); app.MapGet("/}", () => ""); //~ ASP0017 ASP0018
            app.MapGet("/j1", async (HttpContext c) => { await Task.Yield(); return 1; }); app.MapGet("/j2", (HttpContext c) => Task.FromResult(1)); RequestDelegate rd = c => Task.FromResult(1); rd = c => { return Task.FromResult("a"); }; app.Run(c => Task.FromResult(1)); app.Use(next => c => Task.FromResult(1)); rd = Rd; rd = c => Task.CompletedTask; rd = async c => { await Task.Yield(); }; //~ ASP0016
        }
        private Task<int> Rd(HttpContext c) => Task.FromResult(1);
        private IActionResult Act() => new OkResult(); //~ ASP0004
        [Authorize] public string Hello() => "";
        public void Builders(string[] args)
        {
            var b = WebApplication.CreateBuilder(args);
            b.Host.ConfigureWebHost(w => { }); b.Host.ConfigureWebHostDefaults(w => { }); b.WebHost.Configure(a => { }); b.WebHost.Configure((x, a) => { }); b.WebHost.UseStartup<Startup>(); b.WebHost.UseStartup(typeof(Startup)); //~ ASP0008 ASP0009 ASP0010
            b.Host.ConfigureLogging(l => l.AddConsole()); b.WebHost.ConfigureLogging(l => l.AddConsole()); b.Host.ConfigureLogging((c, l) => { l.AddConsole(); }); b.Host.ConfigureServices(s => s.AddRouting()); b.WebHost.ConfigureServices(s => { s.AddRouting(); }); b.Host.ConfigureServices((c, s) => s.AddRouting()); //~ ASP0011 ASP0012
            b.Host.ConfigureAppConfiguration(c => c.AddJsonFile("a")); b.WebHost.ConfigureAppConfiguration(c => c.AddJsonFile("a")); b.Host.ConfigureHostConfiguration(c => c.AddJsonFile("a")); b.Host.ConfigureAppConfiguration((h, c) => c.AddJsonFile("a")); //~ ASP0013
            b.Services.AddAuthorization(o => { o.AddPolicy("a", p => p.RequireRole("b")); }); b.Services.AddAuthorization(); b.Services.AddAuthorization(o => o.AddPolicy("a", p => p.RequireRole("b"))); b.Services.AddAuthorization(o => { o.DefaultPolicy = null; o.AddPolicy("c", p => { }); }); b.Services.AddAuthorization(o => { Console.WriteLine(); }); //~ ASP0025
            b.WebHost.ConfigureKestrel(k => { k.Listen(IPAddress.Any, 1); k.Listen(IPAddress.IPv6Any, 1); k.Listen(IPAddress.Loopback, 1); k.Listen(IPAddress.Parse("0.0.0.0"), 2); k.Listen(IPAddress.Any, 1, l => { }); k.Listen(new IPEndPoint(IPAddress.Any, 1)); }); //~ ASP0028
            var app = b.Build(); app.UseRouting(); app.UseEndpoints(e => { e.MapGet("/", () => ""); }); app.UseEndpoints(e => e.MapControllers()); app.UseEndpoints(e => { }); //~ ASP0014
            app.UseEndpoints(e => { e.MapGet("/q", () => ""); e.MapControllers(); }); //~ ASP0014
        }
        public void Headers(HttpContext c, IHeaderDictionary h, HttpRequest r)
        {
            _ = h["Content-Type"]; h["content-type"] = "a"; _ = c.Request.Headers["X-Content-Type-Options"]; _ = r.Headers["Foo"]; h.Add("a", "b"); h.Add("Content-Type", "b"); c.Response.Headers.Add("X", "b"); h.Append("a", "b"); IDictionary<string, Microsoft.Extensions.Primitives.StringValues> d = h; d.Add("a", "b"); _ = h["Accept"].ToString(); const string k = "Accept"; _ = h[k]; _ = h[Microsoft.Net.Http.Headers.HeaderNames.Accept]; h.Remove("Accept"); h.TryGetValue("Accept", out _); h["ETag"] += "a"; _ = new HeaderDictionary()["Accept"]; //~ ASP0015 ASP0019
        }
    }
    [Authorize] public class C1 : ControllerBase { [AllowAnonymous] public void A() { } [HttpGet("a")] public void B() { } [HttpGet("a")] public void C() { } [HttpGet("{x}")] public void D(int x) { } [HttpGet("{y}")] public void E(int y) { } [HttpPost("a")] public void F() { } } //~ ASP0023
    [AllowAnonymous] public class C2 : ControllerBase { [Authorize] public void A() { } public void B() { } [Authorize, AllowAnonymous] public void C() { } } //~ ASP0026
    [AllowAnonymous] public class C3 : ControllerBase { } [Authorize] public class C4 : C3 { [Authorize("x")] public void A() { } } public class C5 : C3 { [Authorize] public void A() { } } //~ ASP0026
    [Microsoft.AspNetCore.Mvc.Route("api/[controller]")] public class C6 : Controller { [HttpGet] public void A() { } [HttpGet] public void B() { } [Microsoft.AspNetCore.Mvc.Route("z")] public void C() { } [Microsoft.AspNetCore.Mvc.Route("z")] public void D() { } [HttpGet("[action]")] public void E() { } [HttpGet("E")] public void F() { } [HttpGet("/abs"), HttpGet("abs2")] public void G() { } [HttpGet("/abs")] public void H() { } [HttpGet("n"), ActionName("q")] public void I() { } [HttpGet("n", Order = 1)] public void J() { } } //~ ASP0023
    public class R1 : ComponentBase //~ BL0002
    {
        [Parameter] public string A { get; private set; } [Parameter] public string B { get; } [Parameter] private string C { get; set; } [Parameter] internal string D { get; set; } [Parameter] protected string E { get; set; } [Parameter] public string F { get; set; } [Parameter] public string G { get; init; } //~ BL0001 BL0004
        [Parameter(CaptureUnmatchedValues = true)] public Dictionary<string, object> H { get; set; } [Parameter(CaptureUnmatchedValues = true)] public IDictionary<string, object> I { get; set; }
        private string _j; [Parameter] public string J { get => _j; set => _j = value; } [Parameter] public string K { get { return _j; } set { _j = value; } } [Parameter] public string L { get; set { field = value; } }
        [SupplyParameterFromForm] public Cx N { get; set; } = new(); [SupplyParameterFromForm] public Cx N2 { get; set; } [SupplyParameterFromForm] public Cx N3 { get; set; } = null; [PersistentState] public Cx O { get; set; } = new(); [PersistentState] public string O2 { get; set; } = default; [CascadingParameter] public string P { get; private set; } //~ BL0008 BL0009
        protected override void BuildRenderTree(RenderTreeBuilder b) { var i = 0; b.OpenElement(0, "a"); b.AddContent(i, "x"); b.AddContent(i++, "x"); b.AddContent(1 + 1, "y"); b.AddContent(sequence: i, "x"); const int q = 3; b.AddContent(q, ""); b.CloseElement(); b.AddAttribute(M1(), "z"); } //~ ASP0006
        private static int M1() => 1;
        public void Use(R1 other) { other.F = "a"; F = "b"; this.F = "c"; new R1 { F = "x" }.ToString(); other.H = null; var f = other.F; Console.WriteLine(f); }
    }
    public class R2 : ComponentBase { [Parameter(CaptureUnmatchedValues = true)] public Dictionary<string, string> H { get; set; } } public class R3 : ComponentBase { [Parameter(CaptureUnmatchedValues = true)] public IReadOnlyDictionary<string, object> H { get; set; } } public class R4 : ComponentBase { [Parameter(CaptureUnmatchedValues = true)] public object H { get; set; } } public class R5 { [Parameter] private string A { get; set; } public void Q(R1 r) { r.F = "1"; } } //~ BL0003 BL0004 BL0005
    public class R6 : ComponentBase { public RenderTreeFrame F1; public void A(RenderTreeEdit e, ArrayRange<int> r) { RenderBatch b = default; Console.WriteLine($"{e}{b}{r}"); } private RenderTreeDiff P { get; set; } public RenderTreeFrameType T() => RenderTreeFrameType.None; } //~ BL0006
}
