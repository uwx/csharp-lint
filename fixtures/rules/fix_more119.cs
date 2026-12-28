// rules: UseNameofForDependencyProperty
using System;

namespace System.Windows
{
    public class DependencyProperty
    {
        public static DependencyProperty Register(string name, Type type, Type owner, object metadata) => new DependencyProperty();
    }
}

namespace More119
{
    public class Page
    {
        public static readonly System.Windows.DependencyProperty PageVisibilityProperty = System.Windows.DependencyProperty.Register("PageVisibility", typeof(object), typeof(Page), null); //~ UseNameofForDependencyProperty
        public object? PageVisibility { get; set; }
    }
}
