// rules: CA1019 CA1033 CA2234 CA5399
using System;
using System.Collections;
using System.Net.Http;

namespace P
{
    public sealed class MyAttribute : Attribute
    {
        public MyAttribute(string name) //~ CA1019
        {
            _ = name;
        }
    }

    public sealed class GoodAttribute : Attribute
    {
        public GoodAttribute(string name) { }
        public string Name { get; }
    }

    public sealed class FieldAttribute : Attribute
    {
        public FieldAttribute(string name) { } //~ CA1019
        public string name;
    }

    public sealed class WritableAttribute : Attribute
    {
        public WritableAttribute(string name) { }
        public string Name { get; set; } //~ CA1019
    }

    public interface IThing { void Do(); }

    public class Explicit : IThing
    {
        void IThing.Do() { }
    }

    public class Enumerable : IEnumerable
    {
        IEnumerator IEnumerable.GetEnumerator() => null; //~ CA1033
    }

    public static class Http
    {
        public static HttpClient Make(HttpClientHandler handler) => new HttpClient(handler);

        public static void Call()
        {
            var handler = new HttpClientHandler();
            _ = new HttpClient(new HttpClientHandler()); //~ CA5399
            _ = new HttpClient(handler); //~ CA5399
        }

        private static void Load(string path)
        {
            _ = path;
        }

        private static void Load(Uri path)
        {
            _ = path;
        }

        public static void UseUri()
        {
            Load("x"); //~ CA2234
        }
    }
}
