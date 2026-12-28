// rules: AsyncVoidEventHandlerMethod
using System;
using System.Threading.Tasks;

namespace More68;

public static class Events
{
    public static async Task Event(object sender, EventArgs e)
    {
        await Task.Yield();
    }
}
