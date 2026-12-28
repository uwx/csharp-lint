// rules: CA3004 CA3005 CA3007 CA3008 CA3009
using System;
using System.Collections.Specialized;
using System.Data;
using System.DirectoryServices;
using System.IO;
using System.Web;
using System.Xml;
using System.Xml.XPath;

namespace System.Web
{
    public class HttpCookie { public string Value { get; set; } }
    public class HttpCookieCollection { public HttpCookie this[string k] => null; }
    public class HttpServerUtility { public string HtmlEncode(string s) => s; }
    public class HttpRequest { public string this[string k] => null; public NameValueCollection Form { get; } public NameValueCollection QueryString { get; } public string RawUrl { get; } public Uri Url { get; } public string UserAgent { get; } public string Path { get; } public string PathInfo { get; } public HttpCookieCollection Cookies { get; } public Uri UrlReferrer { get; } }
    public class HttpResponse { public string RedirectLocation { get; set; } public void Write(string s) { } public void Write(object o) { } public void Redirect(string url) { } public void RedirectPermanent(string url) { } }
}
namespace System.Web.UI
{
    public class Page { public HttpRequest Request { get; } public HttpResponse Response { get; } public HttpServerUtility Server { get; } }
}
namespace System.DirectoryServices
{
    public class DirectorySearcher { public DirectorySearcher(string filter) { } public string Filter { get; set; } }
    public class DirectoryEntry { public DirectoryEntry(string path) { } public string Path { get; set; } }
}
namespace NetInjection
{
    using System.Web.UI;
    public class Wb : Page
    {
        protected void A() { string q = Request.Form["a"]; Response.Redirect(q); Response.Write(q); Response.Redirect("a"); Response.RedirectPermanent(q); Response.RedirectLocation = q; } //~ CA3007
        protected void C() { try { A(); } catch (Exception e) { Response.Write(e.Message); Response.Write(e); Response.Write(e.StackTrace); Response.Write(e.ToString()); Response.Write("a"); } } //~ CA3004
        protected void D() { string q = Request["a"]; var s = new DirectorySearcher("a" + q); s.Filter = q; var e = new DirectoryEntry(q); e.Path = q; Console.WriteLine(s); } //~ CA3005
        protected void E(XmlDocument d, XPathNavigator n, XmlNode k) { string q = Request["a"]; d.SelectNodes(q); d.SelectSingleNode("a" + q); n.Select(q); n.Compile(q); n.Evaluate(q); n.Matches(q); XPathExpression.Compile(q); k.SelectNodes(q); var x = new XPathDocument(q); Console.WriteLine(x); } //~ CA3008
        protected void F(XmlDocument d, XmlElement k, XmlWriter w) { string q = Request["a"]; d.InnerXml = q; d.LoadXml(q); k.InnerXml = q; w.WriteRaw(q); w.WriteString(q); var t = d.CreateElement("a"); t.InnerXml = q; t.InnerText = q; var x = new XmlTextReader(new StringReader(q)); Console.WriteLine(x); } //~ CA3009
        protected void H(string p) { Response.Redirect(p); var q = Server.HtmlEncode(Request["a"]); Response.Redirect(q); var r = Request["a"].Trim().ToLower(); Response.Redirect(r); Response.Redirect($"{Request.RawUrl}?a"); Response.Redirect(string.Format("{0}", Request.Url)); Response.Redirect(Request.UserAgent); Go(Request["a"]); Response.Redirect(Request.Path); Response.Redirect(Request.PathInfo); Response.Redirect(Request.Cookies["a"].Value); Response.Redirect(Request.UrlReferrer.ToString()); } //~ CA3007
        private void Go(string s) { Response.Redirect(s); } //~ CA3007
    }
}
