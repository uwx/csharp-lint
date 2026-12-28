// rules: UseDeconstruction
using System;

namespace More98;

public sealed record Board(string Key, int[] CarKeys);

public static class Usage
{
    public static int Pick(Board[] boards)
    {
        var selected = boards[0]; //~ UseDeconstruction
        var key = selected.Key;
        return key.Length + selected.CarKeys.Length;
    }
}
