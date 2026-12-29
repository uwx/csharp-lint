// rules: Odin.OdinMemberPresentInMultipleGroups Odin.OdinMemberWrongGroupingAttribute Odin.OdinUnknownGroupingPath
using System;
using Sirenix.OdinInspector;

namespace Sirenix.OdinInspector
{
    [AttributeUsage(AttributeTargets.Field | AttributeTargets.Property)]
    public class BoxGroupAttribute : Attribute
    {
        public BoxGroupAttribute(string group) { }
    }
    [AttributeUsage(AttributeTargets.Field | AttributeTargets.Property)]
    public class HorizontalGroupAttribute : Attribute
    {
        public HorizontalGroupAttribute(string group) { }
    }
    [AttributeUsage(AttributeTargets.Field | AttributeTargets.Property)]
    public class VerticalGroupAttribute : Attribute
    {
        public VerticalGroupAttribute(string groupId) { }
    }
    [AttributeUsage(AttributeTargets.Field | AttributeTargets.Property)]
    public class TabGroupAttribute : Attribute
    {
        public TabGroupAttribute(string group, string tab = "") { }
    }
}

namespace OdinTest
{
    public class Example
    {
        [BoxGroup("MyGroup")] public int field1;
        [BoxGroup("MyGroup")] public int field2;

        [BoxGroup("General/Settings")] public int field3;

        [BoxGroup("Stats")] public int top;
        [BoxGroup("Stats/Offense")] [BoxGroup("Stats/Defense")] public int value;

        [BoxGroup("Nested")] [BoxGroup("Nested/Child")] public int nested;

        [TabGroup("Tabs", "One")] public int tab1;
        [TabGroup("Tabs", "Two")] public int tab2;
    }
}
