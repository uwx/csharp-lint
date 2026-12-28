// rules: AsyncVoidEventHandlerMethod
using System;
using System.Threading.Tasks;

namespace More68;

public static class Events
{
    public static async void Event(object sender, EventArgs e) //~ AsyncVoidEventHandlerMethod
    {
        await Task.Yield();
    }
}
