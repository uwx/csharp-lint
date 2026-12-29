// rules: PropertyNotResolved
using System;
using System.Collections.Generic;

namespace System.ComponentModel.DataAnnotations
{
    [AttributeUsage(AttributeTargets.Property | AttributeTargets.Field)]
    public class CompareAttribute : Attribute
    {
        public CompareAttribute(string otherProperty) { }
    }
}

namespace System.ComponentModel.DataAnnotations.Schema
{
    [AttributeUsage(AttributeTargets.Property | AttributeTargets.Field)]
    public class ForeignKeyAttribute : Attribute
    {
        public ForeignKeyAttribute(string name) { }
    }

    [AttributeUsage(AttributeTargets.Property | AttributeTargets.Field)]
    public class InversePropertyAttribute : Attribute
    {
        public InversePropertyAttribute(string property) { }
    }
}

namespace Microsoft.AspNetCore.Mvc
{
    [AttributeUsage(AttributeTargets.Property)]
    public class RemoteAttribute : Attribute
    {
        public RemoteAttribute(string action) { }
        public string AdditionalFields { get; set; } = "";
    }

    [AttributeUsage(AttributeTargets.Parameter | AttributeTargets.Class)]
    public class BindAttribute : Attribute
    {
        public string Include { get; set; } = "";
    }
}

namespace System.Windows.Markup
{
    [AttributeUsage(AttributeTargets.Class)]
    public class ContentPropertyAttribute : Attribute
    {
        public ContentPropertyAttribute(string name) { }
    }
}

namespace System.ComponentModel
{
    [AttributeUsage(AttributeTargets.Class)]
    public class DefaultPropertyAttribute : Attribute
    {
        public DefaultPropertyAttribute(string name) { }
    }
}

namespace P
{
    [System.ComponentModel.DefaultProperty("Name")]
    [System.Windows.Markup.ContentProperty("Name")]
    public class Person
    {
        public string Name { get; set; } = "";
        public Person? Other { get; set; }

        [System.ComponentModel.DataAnnotations.Compare("Name")]
        public string Good { get; set; } = "";

        [System.ComponentModel.DataAnnotations.Compare("Missing")]
        public string Bad { get; set; } = "";

        [System.ComponentModel.DataAnnotations.Schema.ForeignKey("Name")]
        public Person? GoodNav { get; set; }

        [System.ComponentModel.DataAnnotations.Schema.ForeignKey("Nope")]
        public Person? BadNav { get; set; }

        [System.ComponentModel.DataAnnotations.Schema.InverseProperty("Other")]
        public List<Person> GoodChildren { get; set; } = new List<Person>();

        [System.ComponentModel.DataAnnotations.Schema.InverseProperty("Nope")]
        public List<Person> BadChildren { get; set; } = new List<Person>();

        [Microsoft.AspNetCore.Mvc.Remote("Act", AdditionalFields = "Name")]
        public string GoodRemote { get; set; } = "";

        [Microsoft.AspNetCore.Mvc.Remote("Act", AdditionalFields = "Nope")]
        public string BadRemote { get; set; } = "";

        public void Action([Microsoft.AspNetCore.Mvc.Bind(Include = "Name")] Person model, [Microsoft.AspNetCore.Mvc.Bind(Include = "Nope")] Person bad)
        {
        }
    }

    [System.ComponentModel.DefaultProperty("Missing")]
    [System.Windows.Markup.ContentProperty("Missing")]
    public class Bad
    {
        public string Name { get; set; } = "";
    }
}
