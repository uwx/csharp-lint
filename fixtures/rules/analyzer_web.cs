// rules: CA1828 CA2262 CA2305 CA2310 CA2311 CA2312 CA2315 CA2321 CA2322 CA2326 CA2327 CA2329 CA3002 CA3003 CA3006 CA3011 CA3012 CA3147 CA5363 CA5365 CA5368 CA5382 CA5396 CA5404 CA5405
#nullable disable
using System;
using System.Collections.Generic;
using System.Data;
using System.IO;
using System.Net.Http;
using System.Runtime.Serialization;
using System.Threading.Tasks;
using System.Web;
using System.Web.Mvc;
using System.Web.Script.Serialization;
using System.Web.UI;
using Newtonsoft.Json;

namespace System.Web.UI
{
    public class Page { public string ViewStateUserKey { get; set; } protected virtual void OnInit(EventArgs e) { } }
    public class LosFormatter { public object Deserialize(Stream s) => null; public object Deserialize(string s) => null; }
    public class ObjectStateFormatter { public object Deserialize(Stream s) => null; public object Deserialize(string s) => null; }
}
namespace System.Web.Script.Serialization
{
    public abstract class JavaScriptTypeResolver { }
    public class SimpleTypeResolver : JavaScriptTypeResolver { }
    public class JavaScriptSerializer { public JavaScriptSerializer() { } public JavaScriptSerializer(JavaScriptTypeResolver r) { } public T Deserialize<T>(string s) => default; public object DeserializeObject(string s) => null; public object Deserialize(string s, Type t) => null; }
}
namespace System.Web.Configuration { public class HttpRuntimeSection { public bool EnableHeaderChecking { get; set; } } }
namespace System.Web
{
    public sealed class HttpCookie { public HttpCookie(string n) { } public bool HttpOnly { get; set; } public bool Secure { get; set; } }
    public class HttpRequest { public string this[string k] => null; public string QueryString { get; set; } public System.Collections.Specialized.NameValueCollection Form { get; } }
    public class HttpResponse { public void Write(string s) { } public void Redirect(string s) { } }
}
namespace System.Web.Mvc
{
    public class Controller { } public abstract class ActionResult { } [AttributeUsage(AttributeTargets.All, AllowMultiple = true)] public class ValidateInputAttribute : Attribute { public ValidateInputAttribute(bool b) { } }
    public class HttpPostAttribute : Attribute { } public class HttpGetAttribute : Attribute { } public class HttpPutAttribute : Attribute { } public class HttpDeleteAttribute : Attribute { } public class HttpPatchAttribute : Attribute { } public class ValidateAntiForgeryTokenAttribute : Attribute { } public class AcceptVerbsAttribute : Attribute { public AcceptVerbsAttribute(HttpVerbs v) { } public AcceptVerbsAttribute(params string[] v) { } } [Flags] public enum HttpVerbs { Get = 1, Post = 2, Put = 4, Delete = 8 }
}
namespace System.Runtime.Serialization { public class NetDataContractSerializer { public SerializationBinder Binder { get; set; } public object Deserialize(Stream s) => null; public object ReadObject(System.Xml.XmlReader r) => null; } }
namespace System.Xml.Xsl2 { }
namespace Newtonsoft.Json
{
    [Flags] public enum TypeNameHandling { None = 0, Objects = 1, Arrays = 2, All = 3, Auto = 4 }
    public class JsonSerializerSettings { public TypeNameHandling TypeNameHandling { get; set; } public Serialization.ISerializationBinder SerializationBinder { get; set; } public SerializationBinder Binder { get; set; } }
    public class JsonSerializer { public TypeNameHandling TypeNameHandling { get; set; } public Serialization.ISerializationBinder SerializationBinder { get; set; } public SerializationBinder Binder { get; set; } public object Deserialize(TextReader r, Type t) => null; public T Deserialize<T>(TextReader r) => default; public static JsonSerializer Create(JsonSerializerSettings s) => null; }
    public static class JsonConvert { public static T DeserializeObject<T>(string s, JsonSerializerSettings t) => default; public static object DeserializeObject(string s) => null; public static string SerializeObject(object o, JsonSerializerSettings t) => null; public static Func<JsonSerializerSettings> DefaultSettings { get; set; } }
    public class JsonPropertyAttribute : Attribute { public TypeNameHandling TypeNameHandling { get; set; } }
}
namespace Newtonsoft.Json.Serialization { public interface ISerializationBinder { } }
namespace Microsoft.AspNetCore.Http { public class CookieOptions { public bool Secure { get; set; } public bool HttpOnly { get; set; } } public interface IResponseCookies { void Append(string k, string v); void Append(string k, string v, CookieOptions o); } }
namespace Microsoft.AspNetCore.Http.Internal { public class ResponseCookies : IResponseCookies { public void Append(string k, string v) { } public void Append(string k, string v, CookieOptions o) { } } }
namespace Microsoft.AspNetCore.Mvc
{
    public abstract class ControllerBase { } public abstract class Controller : ControllerBase { } public class NonActionAttribute : Attribute { } public class ValidateAntiForgeryTokenAttribute : Attribute, Filters.IFilterMetadata { } public class AutoValidateAntiforgeryTokenAttribute : Attribute, Filters.IFilterMetadata { } public class HttpPostAttribute : Routing.HttpMethodAttribute { } public class HttpGetAttribute : Routing.HttpMethodAttribute { } public class HttpPutAttribute : Routing.HttpMethodAttribute { } public class HttpDeleteAttribute : Routing.HttpMethodAttribute { } public class HttpPatchAttribute : Routing.HttpMethodAttribute { } public class FromBodyAttribute : Attribute { }
}
namespace Microsoft.AspNetCore.Mvc.Routing { public class HttpMethodAttribute : Attribute { } }
namespace Microsoft.AspNetCore.Mvc.Filters { public interface IFilterMetadata { } public class FilterCollection : List<IFilterMetadata> { public IFilterMetadata Add(Type t) => null; } }
namespace Microsoft.AspNetCore.Antiforgery { public interface IAntiforgery { } }
namespace Microsoft.IdentityModel.Tokens { public abstract class SecurityToken { } public delegate bool AudienceValidator(IEnumerable<string> a, SecurityToken t, TokenValidationParameters v); public delegate bool LifetimeValidator(DateTime? a, DateTime? b, SecurityToken t, TokenValidationParameters v); public class TokenValidationParameters { public bool RequireExpirationTime { get; set; } public bool ValidateAudience { get; set; } public bool ValidateIssuer { get; set; } public bool ValidateLifetime { get; set; } public bool RequireSignedTokens { get; set; } public bool SaveSigninToken { get; set; } public AudienceValidator AudienceValidator { get; set; } public LifetimeValidator LifetimeValidator { get; set; } } }
namespace Microsoft.EntityFrameworkCore { public static class EntityFrameworkQueryableExtensions { public static Task<int> CountAsync<T>(this System.Linq.IQueryable<T> q) => null; public static Task<long> LongCountAsync<T>(this System.Linq.IQueryable<T> q) => null; public static Task<bool> AnyAsync<T>(this System.Linq.IQueryable<T> q) => null; } }
namespace Microsoft.Extensions.Logging { public enum LogLevel { A } public interface ILogger { } public static class LoggerExtensions { public static void LogInformation(this ILogger l, string message, params object[] args) { } } [AttributeUsage(AttributeTargets.Method)] public sealed class LoggerMessageAttribute : Attribute { public string Message { get; set; } } }
namespace Microsoft.WindowsAzure.Storage { public class CloudStorageAccount { public string GetSharedAccessSignature(object p) => null; } public enum SharedAccessProtocol { HttpsOnly = 1, HttpsOrHttp = 2 } }

namespace A7
{
    using Microsoft.EntityFrameworkCore;
    using Microsoft.Extensions.Logging;
    using Microsoft.IdentityModel.Tokens;
    using System.Linq;
    public static class De
    {
        public static void A(Stream s, string t, SerializationBinder b)
        {
            new LosFormatter().Deserialize(s); new LosFormatter().Deserialize(t); new ObjectStateFormatter().Deserialize(s); //~ CA2305 CA2315
            var n = new NetDataContractSerializer(); n.Deserialize(s); n.ReadObject((System.Xml.XmlReader)null); var n2 = new NetDataContractSerializer { Binder = b }; n2.Deserialize(s); var n3 = new NetDataContractSerializer { Binder = null }; n3.Deserialize(s); //~ CA2310 CA2311 CA2312
            var j = new JavaScriptSerializer(new SimpleTypeResolver()); j.Deserialize<int>(t); j.DeserializeObject(t); var j2 = new JavaScriptSerializer(); j2.Deserialize<int>(t); //~ CA2321
        }
        public static void B(JavaScriptSerializer j, NetDataContractSerializer n, string t, Stream s, bool c) { j.DeserializeObject(t); n.Deserialize(s); JavaScriptTypeResolver r = null; if (c) r = new SimpleTypeResolver(); new JavaScriptSerializer(r).DeserializeObject(t); } //~ CA2310 CA2312 CA2321 CA2322
        public static void C(string t, TextReader r, Newtonsoft.Json.Serialization.ISerializationBinder b, JsonSerializerSettings p)
        {
            var s = new JsonSerializerSettings { TypeNameHandling = TypeNameHandling.All }; JsonConvert.DeserializeObject<int>(t, s); var s2 = new JsonSerializerSettings { TypeNameHandling = TypeNameHandling.Auto, SerializationBinder = b }; JsonConvert.DeserializeObject<int>(t, s2); var s3 = new JsonSerializerSettings(); JsonConvert.DeserializeObject<int>(t, s3); JsonConvert.DeserializeObject<int>(t, p); s3.TypeNameHandling = TypeNameHandling.None; //~ CA2326
            var k = new JsonSerializer { TypeNameHandling = TypeNameHandling.Objects }; k.Deserialize<int>(r); var k2 = new JsonSerializer(); k2.TypeNameHandling = (TypeNameHandling)4; k2.Deserialize(r, typeof(int)); var k3 = JsonSerializer.Create(s); k3.Deserialize<int>(r); JsonConvert.DefaultSettings = () => new JsonSerializerSettings { TypeNameHandling = TypeNameHandling.All }; //~ CA2326 CA2327 CA2329
        }
        [JsonProperty(TypeNameHandling = TypeNameHandling.All)] public static int Pq { get; set; } //~ CA2326
        public static readonly JsonSerializerSettings Ss = new JsonSerializerSettings { TypeNameHandling = TypeNameHandling.All }; //~ CA2326 CA2327
    }
    public class P1 : Page { protected override void OnInit(EventArgs e) { } } public class P2 : Page { protected override void OnInit(EventArgs e) { ViewStateUserKey = "a"; } } public class P3 : Page { } //~ CA5368
    public static class Ck { public static void A(HttpRequest q, HttpResponse p, bool b) { var c = new HttpCookie("a"); var d = new HttpCookie("a") { HttpOnly = true }; var e = new HttpCookie("a"); e.HttpOnly = b; e.HttpOnly = false; p.Write(q["a"]); p.Redirect(q.QueryString); new System.Web.Configuration.HttpRuntimeSection().EnableHeaderChecking = false; Console.WriteLine($"{c}{d}{e}"); File.ReadAllText(q["x"]); System.Diagnostics.Process.Start(q["a"]); new System.Data.SqlClient2.SqlCommand2(q["a"]); System.Text.RegularExpressions.Regex.IsMatch("a", q.Form["a"]); System.Reflection.Assembly.LoadFrom(q["a"]); } } //~ CA3002 CA3003 CA3006 CA3011 CA3012 CA5365 CA5396
    public class HomeController : System.Web.Mvc.Controller { public ActionResult A() => null; [System.Web.Mvc.HttpPost] public ActionResult B(int a) => null; [System.Web.Mvc.HttpPost, System.Web.Mvc.ValidateAntiForgeryToken] public ActionResult C(int a) => null; [System.Web.Mvc.HttpGet, System.Web.Mvc.ValidateAntiForgeryToken] public ActionResult D() => null; [ValidateInput(false)] [System.Web.Mvc.HttpGet] public ActionResult E() => null; [AcceptVerbs(HttpVerbs.Post)] public ActionResult F() => null; [AcceptVerbs(HttpVerbs.Get | HttpVerbs.Post)] public ActionResult G() => null; [System.Web.Mvc.ValidateAntiForgeryToken] public ActionResult H() => null; [System.Web.Mvc.HttpPut] public string I() => null; [System.Web.Mvc.HttpDelete] public ActionResult J() => null; } //~ CA3147 CA5363
    public class CoreController : Microsoft.AspNetCore.Mvc.Controller { public object A() => null; [Microsoft.AspNetCore.Mvc.HttpPost] public object B(int a) => null; [Microsoft.AspNetCore.Mvc.HttpPost, Microsoft.AspNetCore.Mvc.ValidateAntiForgeryToken] public object C(int a) => null; [Microsoft.AspNetCore.Mvc.HttpDelete] public object D() => null; [Microsoft.AspNetCore.Mvc.NonAction] public object E() => null; [Microsoft.AspNetCore.Mvc.HttpGet] public object F() => null; public object G(int a) { File.Delete("a"); return null; } }
    public static class Co { public static void A(Microsoft.AspNetCore.Http.Internal.ResponseCookies c, Microsoft.AspNetCore.Http.CookieOptions q, bool b) { c.Append("a", "b"); c.Append("a", "b", new Microsoft.AspNetCore.Http.CookieOptions()); c.Append("a", "b", new Microsoft.AspNetCore.Http.CookieOptions { Secure = true }); c.Append("a", "b", new Microsoft.AspNetCore.Http.CookieOptions { Secure = false }); var o = new Microsoft.AspNetCore.Http.CookieOptions(); o.Secure = b; c.Append("a", "b", o); c.Append("a", "b", q); if (b) o.Secure = true; c.Append("a", "b", o); } } //~ CA5382
    public static class Tk { public static void A(bool b) { var p = new TokenValidationParameters { RequireExpirationTime = false, ValidateAudience = false, ValidateIssuer = false, ValidateLifetime = false, RequireSignedTokens = false, SaveSigninToken = false }; p.ValidateAudience = false; p.ValidateAudience = b; p.AudienceValidator = (a, t, v) => true; p.AudienceValidator = (a, t, v) => { return true; }; p.LifetimeValidator = (a, c, t, v) => b; p.LifetimeValidator = delegate { return true; }; p.AudienceValidator = Val; } static bool Val(IEnumerable<string> a, SecurityToken t, TokenValidationParameters v) { return true; } } //~ CA5404 CA5405
    public static class Ef { public static async Task A(IQueryable<int> q) { if (await q.CountAsync() > 0) { } if (await q.LongCountAsync() == 0) { } if (0 != await q.CountAsync()) { } if (await q.CountAsync() > 1) { } if (await q.CountAsync() >= 1) { } } } //~ CA1828
    public static partial class Lg { public static void A(ILogger l, string s) { l.LogInformation("{a", 1); l.LogInformation("{a}", 1); l.LogInformation("a}", 1); l.LogInformation("{{a}", 1); l.LogInformation("{a{b}}", 1); l.LogInformation("{}", 1); l.LogInformation(s, 1); l.LogInformation("{a}}", 1); } }
    public static class Hd { public static void A() { var h = new HttpClientHandler(); h.MaxResponseHeadersLength = 64; h.MaxResponseHeadersLength = 512; h.MaxResponseHeadersLength = 513; h.MaxResponseHeadersLength = 1024; var k = new HttpClientHandler { MaxResponseHeadersLength = 65536 }; var z = new SocketsHttpHandler { MaxResponseHeadersLength = 65536 }; Console.WriteLine($"{h}{k}{z}"); } } //~ CA2262
    [Serializable] public class Dx { public DataSet A; public DataTable B { get; set; } }
}
namespace System.Data.SqlClient2 { public class SqlCommand2 { public SqlCommand2(string s) { } } }
