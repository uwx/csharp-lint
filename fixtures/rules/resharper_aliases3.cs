// rules: CollectionNeverUpdated.Global CollectionNeverUpdated.Local ConvertIfToOrExpression DuplicatedChainedIfBodies DuplicatedSwitchSectionBodies HeuristicUnreachableCode NotAccessedPrimaryConstructorParameterCompiler UnusedMemberHierarchy.Global UseDeconstruction VariableHidesOuterVariable VirtualMemberNeverOverridden.Global
using System.Collections.Generic;

namespace P
{
    public class Base
    {
        public virtual int V => 1; //~ VirtualMemberNeverOverridden.Global
        public virtual void Prepare() { } //~ UnusedMemberHierarchy.Global
        public virtual bool IsDebugEnabled { get; protected set; } //~ UnusedMemberHierarchy.Global
    }

    public class Derived : Base
    {
        public override void Prepare() => base.Prepare();
        public override bool IsDebugEnabled
        {
            get => base.IsDebugEnabled;
            set => base.IsDebugEnabled = value;
        }
    }

    public class Host
    {
        public List<int> Items { get; set; } //~ CollectionNeverUpdated.Global

        public int Total => Items.Count;

        public bool Read(Derived d) => d.IsDebugEnabled;

        public int Build()
        {
            var empty = new List<int>(); //~ CollectionNeverUpdated.Local
            return empty.Count;
        }

        public void Loop()
        {
            var backfill = true;
            while (backfill)
            {
                break;
            }
        }

        public int Choose(int x)
        {
            var r = x;
            switch (x)
            {
                case 0:
                    r = 1;
                    break;
                default:
                    r = 2;
                    break;
            }
            int Helper() => r;
            return Helper();
        }

        public int Dup(int x)
        {
            if (x == 0)
                x += 1;
            else if (x == 1) //~ DuplicatedChainedIfBodies
                x += 2;
            else if (x == 2)
                x += 2;
            return x;
        }

        public int Sw(int x)
        {
            switch (x)
            {
                case 0: //~ DuplicatedSwitchSectionBodies
                    break;
                case 1:
                    break;
                default:
                    return 0;
            }
            return 1;
        }

        public int Hide()
        {
            var item = 1;
            System.Func<int, int> f = item => item + 1; //~ VariableHidesOuterVariable
            return f(item);
        }

        public int Never(int x)
        {
            bool done = true;
            bool changed = true;
            if (x > 1)
                changed = false;
            if (!changed)
                x++;
            if (!done)
                x--; //~ HeuristicUnreachableCode
            return x;
        }

        public bool Flag(bool cond)
        {
            var flag = false;
            if (cond) //~ ConvertIfToOrExpression
                flag = true;
            return flag;
        }
    }

    public sealed record Board(string Key, int[] CarKeys);

    public sealed class Usage(int used, string unused) //~ NotAccessedPrimaryConstructorParameterCompiler
    {
        public int M() => used;

        public int Pick(Board[] boards)
        {
            var selected = boards[0]; //~ UseDeconstruction
            var key = selected.Key;
            var inline = boards[1];
            var single = boards[2];
            var only = single.Key;
            return key.Length + only.Length + selected.CarKeys.Length + inline.Key.Length + inline.CarKeys.Length;
        }
    }
}
