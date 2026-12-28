// rules: CA2328 CA2330
using System;

namespace Newtonsoft.Json
{
    public enum TypeNameHandling { None, All }
    public class JsonSerializerSettings
    {
        public TypeNameHandling TypeNameHandling { get; set; }
        public object? SerializationBinder { get; set; }
    }
    public class JsonSerializer
    {
        public TypeNameHandling TypeNameHandling { get; set; }
        public object? SerializationBinder { get; set; }
    }
}

namespace More
{
    public class Use
    {
        public void F()
        {
            var a = new Newtonsoft.Json.JsonSerializerSettings { TypeNameHandling = Newtonsoft.Json.TypeNameHandling.All }; //~ CA2328
            var b = new Newtonsoft.Json.JsonSerializer { TypeNameHandling = Newtonsoft.Json.TypeNameHandling.All }; //~ CA2330
            var c = new Newtonsoft.Json.JsonSerializerSettings { TypeNameHandling = Newtonsoft.Json.TypeNameHandling.None };
            var d = new Newtonsoft.Json.JsonSerializerSettings { TypeNameHandling = Newtonsoft.Json.TypeNameHandling.All, SerializationBinder = null };
        }
    }
}
