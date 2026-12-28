// rules: CA3061 CA5362 CA5384 CA5403
#nullable enable
using System;
using System.Collections.Generic;
using System.Data;
using System.Diagnostics;
using System.IO;
using System.IO.Compression;
using System.Net;
using System.Net.Http;
using System.Net.Security;
using System.Runtime.InteropServices;
using System.Runtime.Serialization;
using System.Runtime.Serialization.Formatters.Binary;
using System.Security.Cryptography;
using System.Security.Cryptography.X509Certificates;
using System.Text;
using System.Text.RegularExpressions;
using System.Threading.Tasks;
using System.Xml;
using System.Xml.Schema;
using System.Xml.Serialization;
using System.Xml.Xsl;
namespace A5;

public static class Crypto
{
    public static void Iter(byte[] salt, string p) { using var a = new Rfc2898DeriveBytes(p, salt, 1000, HashAlgorithmName.SHA256); using var b = new Rfc2898DeriveBytes(p, salt, 100000, HashAlgorithmName.SHA256); using var c = new Rfc2898DeriveBytes(p, salt); Console.WriteLine($"{a}{b}{c}"); }
    public static void Iter2(byte[] salt, string p, bool f) { int n = 100; if (f) { n = 200000; } using var a = new Rfc2898DeriveBytes(p, salt, n, HashAlgorithmName.SHA256); a.IterationCount = 5; }
    public static void Iv(byte[] iv, byte[] key) { using var a = Aes.Create(); a.IV = iv; using var e = a.CreateEncryptor(); using var g = a.CreateEncryptor(key, iv); Console.WriteLine($"{e}{g}"); }
    public static void Iv2(byte[] key) { using var a = Aes.Create(); a.Key = key; a.GenerateIV(); using var e = a.CreateEncryptor(); using var h = a.CreateEncryptor(key, a.IV); a.Key = new byte[] { 1, 2 }; using var k = a.CreateEncryptor(new byte[] { 1 }, rgbIV: new byte[] { 1, 2 }); Console.WriteLine($"{e}{h}{k}"); }
    public static void Key3() { using var a = Aes.Create(); a.Key = Convert.FromBase64String("AAAA"); a.Key = Encoding.UTF8.GetBytes("abc"); byte[] k = { 1, 2 }; a.Key = k; using var c = new X509Certificate2(new byte[] { 1 }); Console.WriteLine(c); } //~ CA5403
}
public static class Http1
{
    public static void A() { using var h = new HttpClientHandler(); using var c = new HttpClient(h); using var d = new HttpClient(); using var h2 = new HttpClientHandler { CheckCertificateRevocationList = true }; using var c2 = new HttpClient(h2); using var h3 = new HttpClientHandler { CheckCertificateRevocationList = false }; using var c3 = new HttpClient(h3); using var w = new WinHttpHandler2(); using var c4 = new HttpClient(new HttpClientHandler()); }
    public sealed class WinHttpHandler2 : HttpMessageHandler { protected override Task<HttpResponseMessage> SendAsync(HttpRequestMessage r, System.Threading.CancellationToken t) => throw new InvalidOperationException(); }
    public static void Cookie() { var c = new Cookie("a", "b"); c.Secure = false; Console.WriteLine(c); }
}
public static class Inject
{
    public static void Zip(ZipArchive z, string dir) { foreach (var e in z.Entries) { e.ExtractToFile(Path.Combine(dir, e.FullName)); using var s = new FileStream(e.FullName, FileMode.Create); File.OpenWrite(Path.Combine(dir, e.FullName)).Dispose(); var ok = Path.GetFullPath(e.FullName); if (ok.StartsWith(dir, StringComparison.Ordinal)) { e.ExtractToFile(ok); } } }
    public static void Rx(string s) { Console.WriteLine(Regex.IsMatch("a", s)); }
    public static void Env() { var s = Environment.GetEnvironmentVariable("a"); Process.Start(s!); var r = Console.ReadLine(); Process.Start(r!); }
}
public static class Xml1
{
    public static void A(string p, Stream st) { var d = new XmlDocument(); d.Load(p); d.LoadXml("<a/>"); d.InnerXml = p; var d2 = new XmlDocument { XmlResolver = null }; d2.Load(p); var d3 = new XmlDocument { XmlResolver = new XmlUrlResolver() }; d3.Load(p);
        using var r = new XmlTextReader(p); using var r2 = new XmlTextReader(p) { DtdProcessing = DtdProcessing.Parse, XmlResolver = new XmlUrlResolver() }; var s = new XmlReaderSettings { DtdProcessing = DtdProcessing.Parse, XmlResolver = new XmlUrlResolver(), MaxCharactersFromEntities = 0 }; using var r3 = XmlReader.Create(p, s); using var r4 = XmlReader.Create(p); XmlSchema.Read(st, null); }
    public static void B(XmlSchemaCollection c, XmlReader r) { c.Add("a", "b"); c.Add("a", r); } //~ CA3061
}
public class MyDoc : XmlDocument { public MyDoc() { this.XmlResolver = new XmlUrlResolver(); } }
public class MyDoc2 : XmlDocument { public MyDoc2() { } }
public class MyRd : XmlTextReader { public MyRd() { this.DtdProcessing = DtdProcessing.Parse; } }
[Serializable] public class Ptrs { public IntPtr A; public unsafe int* B; [NonSerialized] public IntPtr C; }
[Serializable] public class Rec1 { public Rec1? Next; public Dictionary<string, Rec1>? D; } //~ CA5362
[Serializable] public class Deser : IDeserializationCallback { public void OnDeserialization(object? sender) { File.Delete("a"); } }
[Serializable] public class DataH { public DataSet? S; public DataTable? T { get; set; } }
public static class Formatters
{
    public static void A(Stream s, SerializationBinder b) { var f = new BinaryFormatter(); f.Deserialize(s); var g = new BinaryFormatter { Binder = b }; g.Deserialize(s); var h = new NetDataContractSerializer2(); Console.WriteLine(h); }
}
public class NetDataContractSerializer2 { }
[XmlRoot] public class XR { public DataSet? A { get; set; } }
public static class Certs
{
    public static void A(X509Store store, X509Certificate2 c, SslStream s) { store.Add(c); using var st = new X509Store(StoreName.Root); st.Add(c); using var st2 = new X509Store("Root"); st2.Add(c); using var st3 = new X509Store(StoreName.My); st3.Add(c); ServicePointManager.SecurityProtocol = SecurityProtocolType.Tls12; ServicePointManager.ServerCertificateValidationCallback = null; }
    public static void Sas() { ServicePointManager.CheckCertificateRevocationList = false; AppContext.SetSwitch("Switch.System.Net.DontEnableSchUseStrongCrypto", true); AppContext.SetSwitch("Switch.System.ServiceModel.DisableUsingServicePointManagerSecurityProtocols", true); }
}
public static class Rnd { public static void A() { var r = new Random(); Console.WriteLine(r.Next()); using var d = new RSACryptoServiceProvider(1024); using var e = RSA.Create(1024); using var g = new DSACryptoServiceProvider(); Console.WriteLine($"{d}{e}{g}"); } } //~ CA5384
public static class Pw { public static void A(string p) { using var t = new PasswordDeriveBytes(p, new byte[8]); t.CryptDeriveKey("TripleDES", "SHA1", 192, new byte[8]); using var h = new HMACMD5(); Console.WriteLine(h); } }
