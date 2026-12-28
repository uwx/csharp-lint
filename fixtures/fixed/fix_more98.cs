// rules: UseDeconstruction
using System;

namespace More98;

public sealed record Board(string Key, int[] CarKeys);

public static class Usage
{
    public static int Pick(Board[] boards)
    {
        var (key, carKeys) = boards[0];
        return key.Length + carKeys.Length;
    }
}
