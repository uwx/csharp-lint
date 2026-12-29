// rules: SuggestVarOrType_DeconstructionDeclarations MoveToExistingPositionalDeconstructionPattern CanReplaceCastWithShorterTypeArgument SwitchStatementForEnumMissesDefaultSection ContextValueIsProvided InheritdocConsiderUsage InternalOrPrivateMemberNotDocumented Unity.InefficientPropertyAccess
#nullable enable
using System;
using System.Collections.Generic;
using JetBrains.Annotations;

namespace JetBrains.Annotations
{
    [AttributeUsage(AttributeTargets.All)]
    public sealed class ProvidesContextAttribute : Attribute { }
}

namespace StyleMore
{
    public enum Kind { A, B }

    public static class Switches
    {
        public static int All(Kind k)
        {
            switch (k) { case Kind.A: return 1; case Kind.B: return 2; }
        }

        public static int Missing(Kind k)
        {
            switch (k) { case Kind.A: return 1; }
            return 0;
        }

        public static int WithDefault(Kind k)
        {
            switch (k) { case Kind.A: return 1; case Kind.B: return 2; default: return 0; }
        }
    }

    public interface IBase { }
    public class Derived : IBase { }

    public static class Casts
    {
        public static void DoWork<T>(Func<IEnumerable<T>> action) { Console.WriteLine(action()); }
        public static void Test(IEnumerable<Derived> obj)
        {
            DoWork<IBase>(() => obj);
        }
    }

    public static class Tuples
    {
        public static void Deconstruct(int a, string b)
        {
            var (c, d) = (1, "x");
            Console.WriteLine(c + d);
        }

        public static bool Pattern()
        {
            var t = (width: 0, height: 1, "aa");
            return t is (0, 1, _);
        }
    }

    public class ContextExample
    {
        /// <summary>
        /// 
        /// </summary>
        [ProvidesContext]
        private readonly IService _service = new Service();

        public void Use(INode node)
        {
            Consume(_service);
            Consume(_service);
        }

        public static void Consume(IService service) { }
    }

    public interface IService { }
    public class Service : IService { }
    public interface INode { IGlobalServices GetServices(); }
    public interface IGlobalServices { IService Service { get; } }

    public interface IWorker
    {
        /// <summary>Runs the work.</summary>
        void Run();
    }

    public class Worker : IWorker
    {
        /// <inheritdoc />
        /// <summary>Runs the work.</summary>
        public void Run() { }
    }

    /// <summary>
    /// 
    /// </summary>
    internal class Undocumented
    {
        /// <summary>
        /// 
        /// </summary>
        internal void Work() { }
        /// <summary>
        /// 
        /// </summary>
        private int _value;
    }
}

namespace UnityEngine
{
    public class Object { }
    public class Component : Object { public Transform transform => null!; }
    public class Transform : Component { public Vector3 position { get; set; } public Vector3 localPosition { get; set; } }
    public struct Vector3 { }
    public class MonoBehaviour : Component { }
}

namespace StyleMore
{
    using UnityEngine;

    public class Perf : MonoBehaviour
    {
        public void Update()
        {
            var a = transform.position;
            var b = transform.position;
            Console.WriteLine(a.x + b.y);
        }
    }
}
