// rules: CS8371
using System;

public class C
{
    [field: Obsolete] public int P { get; set; } //~ CS8371
    [field: Obsolete] public int Q { get => 0; set { } }
}
