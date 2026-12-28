// rules: CA2361 CA2362
using System;
using System.ComponentModel;
using System.Data;
using System.Diagnostics;

namespace More
{
    [Serializable]
    [DesignerCategory("Code")]
    public class GeneratedData
    {
        public DataSet Data; //~ CA2362

        [DebuggerNonUserCode]
        public void ReadXmlSerializable(string xml)
        {
            Data.ReadXml(xml); //~ CA2361
        }
    }
}
