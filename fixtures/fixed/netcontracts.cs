// rules: CA1019 CA1033 CA2234 CA5399
using System;
using System.Collections;
using System.Net.Http;

namespace P
{
    public sealed class MyAttribute : Attribute
    {
        public MyAttribute(string name)
        {
            Name = name;
            _ = name;
        }

        public string Name { get; }
    }

    public sealed class GoodAttribute : Attribute
    {
        public GoodAttribute(string name) { }
        public string Name { get; }
    }

    public sealed class FieldAttribute : Attribute
    {
        public FieldAttribute(string name) { Name = name;  }
        public string name;

        public string Name { get; }
    }

    public sealed class WritableAttribute : Attribute
    {
        public WritableAttribute(string name) { }
        public string Name { get; set; }
    }

    public interface IThing { void Do(); }

    public class Explicit : IThing
    {
        void IThing.Do() { }
    }

    public class Enumerable : IEnumerable
    {
        IEnumerator IEnumerable.GetEnumerator() => null;
    }

    public static class Http
    {
        public static HttpClient Make(HttpClientHandler handler) => new HttpClient(handler);

        public static void Call()
        {
            var handler = new HttpClientHandler();
            _ = new HttpClient(new HttpClientHandler());
            _ = new HttpClient(handler);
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
            Load("x");
        }
    }
}
