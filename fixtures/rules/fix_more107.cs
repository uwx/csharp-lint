// rules: EventNeverInvoked
using System;

namespace More107;

public class Ev
{
    public event Action? E; //~ EventNeverInvoked
}
