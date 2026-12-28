// rules: CA5383
using System;

namespace Microsoft.AspNetCore.Http
{
    public class CookieOptions
    {
        public bool Secure { get; set; }
    }
}

namespace More
{
    public class Cookies
    {
        public void F()
        {
            var a = new Microsoft.AspNetCore.Http.CookieOptions { Secure = false }; //~ CA5383
            var b = new Microsoft.AspNetCore.Http.CookieOptions { Secure = true };
        }
    }
}
