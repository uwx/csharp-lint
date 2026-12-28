// rules: Unity.PossibleMisapplicationOfAttributeToMultipleFields
using System;

namespace UnityEngine.Serialization
{
    [AttributeUsage(AttributeTargets.Field, AllowMultiple = true)]
    public sealed class FormerlySerializedAsAttribute : Attribute
    {
        public FormerlySerializedAsAttribute(string oldName) { }
    }
}

namespace More54
{
    using UnityEngine.Serialization;

    public class Fields
    {
        [FormerlySerializedAs("Y2")] //~ Unity.PossibleMisapplicationOfAttributeToMultipleFields
        public int Y2, Y3;
    }
}
