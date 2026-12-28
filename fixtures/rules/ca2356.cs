// rules: CA2356
using System;

namespace System.Web.Services
{
    public class WebMethodAttribute : Attribute { }
}

namespace System.Data
{
    public class DataSet { }
}

namespace More
{
    public class Service
    {
        [System.Web.Services.WebMethod]
        public void Submit(System.Data.DataSet data) { } //~ CA2356
    }
}
