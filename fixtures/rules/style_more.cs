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
            switch (k) { case Kind.A: return 1; case Kind.B: return 2; } //~ SwitchStatementForEnumMissesDefaultSection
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
            DoWork(() => (IEnumerable<IBase>)obj); //~ CanReplaceCastWithShorterTypeArgument
        }
    }

    public static class Tuples
    {
        public static void Deconstruct(int a, string b)
        {
            (int c, string d) = (1, "x"); //~ SuggestVarOrType_DeconstructionDeclarations
            Console.WriteLine(c + d);
        }

        public static bool Pattern()
        {
            var t = (width: 0, height: 1, "aa");
            return t is { width: 0, height: 1 }; //~ MoveToExistingPositionalDeconstructionPattern
        }
    }

    public class ContextExample
    {
        [ProvidesContext]
        private readonly IService _service = new Service(); //~ InternalOrPrivateMemberNotDocumented

        public void Use(INode node)
        {
            Consume(node.GetServices().Service); //~ ContextValueIsProvided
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
        /// <summary>Runs the work.</summary>
        public void Run() { } //~ InheritdocConsiderUsage
    }

    internal class Undocumented //~ InternalOrPrivateMemberNotDocumented
    {
        internal void Work() { } //~ InternalOrPrivateMemberNotDocumented
        private int _value; //~ InternalOrPrivateMemberNotDocumented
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
            var b = transform.position; //~ Unity.InefficientPropertyAccess
            Console.WriteLine(a.x + b.y);
        }
    }
}
