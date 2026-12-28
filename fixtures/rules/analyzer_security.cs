// rules: CA2100 CA2300 CA2301 CA2302 CA2350 CA2351 CA2352 CA2353 CA2355 CA3076 CA5358 CA5359 CA5360 CA5361 CA5364 CA5366 CA5367 CA5369 CA5370 CA5371 CA5372 CA5373 CA5378 CA5379 CA5380 CA5385 CA5386 CA5389 CA5390 CA5393 CA5397 CA5398 CA5401
#nullable enable
using System;
using System.Collections.Generic;
using System.Data;
using System.Data.Common;
using System.Diagnostics;
using System.IO;
using System.IO.Compression;
using System.Linq;
using System.Net;
using System.Net.Http;
using System.Net.Security;
using System.Reflection;
using System.Runtime.InteropServices;
using System.Runtime.Serialization;
using System.Runtime.Serialization.Formatters.Binary;
using System.Security.Authentication;
using System.Security.Cryptography;
using System.Security.Cryptography.X509Certificates;
using System.Text;
using System.Threading;
using System.Threading.Tasks;
using System.Xml;
using System.Xml.Schema;
using System.Xml.Serialization;
using System.Xml.XPath;
using System.Xml.Xsl;
namespace a2;
public class Bf { public object F(Stream s) { var b = new BinaryFormatter(); b.Binder = null; b.Serialize(s, 1); return b.Deserialize(s); } public object G(Stream s, SerializationBinder q) { var b = new BinaryFormatter { Binder = q }; return b.Deserialize(s); } public void H(Stream s) { var d = new DataContractSerializer(typeof(DataSet)); d.ReadObject(s); } } //~ CA2300 CA2301 CA2302 CA2355
public class Ds { public void F(DataSet d, DataTable t, string p, XmlReader r) { d.ReadXml(p); t.ReadXml(p); d.ReadXml(r); d.ReadXmlSchema(p); t.ReadXmlSchema(r); } } //~ CA2350 CA2351 CA5366
[Serializable] public class Dsx { public DataSet? A; private DataTable? _b; public Dsx() { _b = null; Console.WriteLine(_b); } } [XmlRoot] public class Dsy { public DataTable? T { get; set; } } [DataContract] public class Dsz { [DataMember] public DataSet? Q { get; set; } } //~ CA2352 CA2353
public class Xm { public void F(string s, Stream st, TextReader tr) { var d = new XmlDocument(); d.LoadXml(s); d.Load(s); var t = new XmlTextReader(s); t.DtdProcessing = DtdProcessing.Parse; var r = XmlReader.Create(s); var st2 = new XmlReaderSettings { DtdProcessing = DtdProcessing.Parse }; st2.XmlResolver = new XmlUrlResolver(); var x = new XslCompiledTransform(); x.Load(s, XsltSettings.TrustedXslt, new XmlUrlResolver()); XmlSchema.Read(tr, null); XmlSchema.Read(r, null); var c = new XmlSchemaCollection(); var se = new XmlSerializer(typeof(int)); se.Deserialize(st); se.Deserialize(tr); se.Deserialize(r); var v = new XmlValidatingReader(st, XmlNodeType.Element, null); var pd = new XPathDocument(st); var pe = new XPathDocument(r); var xt = new XmlTextReader(st); xt.Read(); d.XmlResolver = new XmlUrlResolver(); var sc = new XmlSchemaSet(); sc.XmlResolver = new XmlUrlResolver(); Console.WriteLine($"{c}{v}{pd}{pe}"); } } //~ CA3076 CA5369 CA5370 CA5371 CA5372
public class Xd : XmlDocument { public Xd() { XmlResolver = new XmlUrlResolver(); } public string W { set { InnerXml = value; } } } public class Xt : XmlTextReader { }
public class Cr { public void F(byte[] k, byte[] iv, string pw) { using var a = MD5.Create(); using var b = SHA1.Create(); using var c = DES.Create(); using var d = TripleDES.Create(); using var e = Aes.Create(); e.Mode = CipherMode.ECB; e.Key = new byte[] { 1, 2 }; e.CreateEncryptor(); e.CreateEncryptor(k, iv); e.IV = iv; e.CreateEncryptor(); using var r = RSA.Create(1024); var p = new Rfc2898DeriveBytes(pw, k, 1000); var p2 = new Rfc2898DeriveBytes(pw, new byte[] { 1, 2, 3, 4, 5, 6, 7, 8 }); p.CryptDeriveKey("a", "b", 1, k); var rn = new Random(); Console.WriteLine(rn.Next()); using var ds = DSA.Create(); var rc = RC2.Create(); var pb = new PasswordDeriveBytes(pw, k); MD5.HashData(k); SHA1.HashData(k); HMACMD5.HashData(k, k); using var hs = new HMACSHA1(k); var g = new AesCng(); r.Encrypt(k, RSAEncryptionPadding.Pkcs1); r.KeySize = 1024; e.Key = Encoding.ASCII.GetBytes("abcdefghijklmnop"); e.Padding = PaddingMode.None; Console.WriteLine($"{p2}{rc}{pb}{g}"); } public void G(byte[] k) { using var r = new RSACryptoServiceProvider(1024); using var a = Aes.Create(); a.CreateEncryptor(a.Key, new byte[16]); } } //~ CA5358 CA5373 CA5379 CA5385 CA5390 CA5401
public class Tl { public void F() { ServicePointManager.SecurityProtocol = SecurityProtocolType.Tls; ServicePointManager.SecurityProtocol = SecurityProtocolType.Tls12; ServicePointManager.SecurityProtocol = (SecurityProtocolType)192; ServicePointManager.SecurityProtocol |= SecurityProtocolType.Tls11; ServicePointManager.ServerCertificateValidationCallback += (a, b, c, d) => true; var h = new HttpClientHandler(); h.ServerCertificateCustomValidationCallback = (a, b, c, d) => true; h.CheckCertificateRevocationList = false; h.SslProtocols = SslProtocols.Tls; h.SslProtocols = SslProtocols.Tls12; var hc = new HttpClient(new HttpClientHandler()); var h2 = new HttpClientHandler { CheckCertificateRevocationList = true }; using var c = new HttpClient(h2); var h3 = new HttpClientHandler(); using var c3 = new HttpClient(h3); h.ServerCertificateCustomValidationCallback = HttpClientHandler.DangerousAcceptAnyServerCertificateValidator; AppContext.SetSwitch("Switch.System.Net.DontEnableSchUseStrongCrypto", true); AppContext.SetSwitch("Switch.System.ServiceModel.DisableUsingServicePointManagerSecurityProtocols", true); Console.WriteLine(hc); } public async Task G(SslStream s) { await s.AuthenticateAsClientAsync("a", null, SslProtocols.Tls11, false); } } //~ CA5359 CA5361 CA5364 CA5378 CA5386 CA5397 CA5398
public class Ce { public void F(byte[] b, X509Store st) { var c = new X509Certificate2(b); st.Add(c); var s = new X509Store(StoreName.Root); s.Add(c); using var s2 = new X509Store("Root"); s2.Add(c); Console.WriteLine(new X509Certificate2("a.pfx", "password")); } } //~ CA5380
public class Zp { public void F(ZipArchive z, string d) { foreach (var e in z.Entries) { e.ExtractToFile(Path.Combine(d, e.FullName)); File.WriteAllText(e.FullName, "a"); } } public void G(ZipArchiveEntry e, string d) { var p = Path.Combine(d, e.FullName); if (!p.StartsWith(d, StringComparison.Ordinal)) return; e.ExtractToFile(p); } } //~ CA5389
public static class Pi { [DllImport("user32.dll")] public static extern int A(int a); [DefaultDllImportSearchPaths(DllImportSearchPath.System32)] [DllImport("user32.dll")] public static extern int B(int a); [DefaultDllImportSearchPaths(DllImportSearchPath.AssemblyDirectory)] [DllImport("k.dll")] public static extern int C(int a); [DllImport("C:\\x\\k.dll")] public static extern int D(int a); [DllImport("k", CharSet = CharSet.Auto, SetLastError = true)] public static extern void E(StringBuilder s, string t); } //~ CA5393
[Serializable] public class Pt { public IntPtr P; private UIntPtr _q; [NonSerialized] private IntPtr _r; public unsafe int* Z; public Pt() { _q = 0; _r = 0; Console.WriteLine($"{_q}{_r}"); } } //~ CA5367
[Serializable] public class Dc : ISerializable, IDeserializationCallback { public string S = ""; public Dc() { } protected Dc(SerializationInfo i, StreamingContext c) { File.Delete("a"); } public void GetObjectData(SerializationInfo i, StreamingContext c) { } public void OnDeserialization(object? sender) { File.Delete(S); } } [Serializable] public class Dc2 { public string S = ""; [OnDeserialized] private void Q(StreamingContext c) { File.Delete(S); } ~Dc2() { File.Delete(S); } [OnDeserializing] public int R() => 1; } //~ CA5360
public class Up { public void F(string sql, DbCommand c, HttpClient h, Process p) { c.CommandText = sql; new WebClient().DownloadString("http://a"); Assembly.LoadFrom(sql); Process.Start(sql); Type.GetType(sql); Path.GetTempFileName(); } public void Env() { var a = Environment.GetEnvironmentVariable("x"); using var c = (DbCommand)null!; c.CommandText = a; Console.WriteLine(Console.ReadLine()); } } //~ CA2100
public class Dir { public void F(Stream s) { using var z = new ZipArchive(s); z.ExtractToDirectory("a"); ZipFile.ExtractToDirectory("a", "b"); } } public class Jw { public string Password = "abc"; const string ApiKey = "abc"; public string G() => ApiKey; public void Sas() { } }
public class Rn { public int F() { var r = new Random(1); return r.Next() + Random.Shared.Next(); } public void S(byte[] a, byte[] b) { if (a.SequenceEqual(b)) { } } }
