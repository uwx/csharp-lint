// rules: SymbolFromNotCopiedLocallyReferenceUsedWarning
using System.Xml;

namespace More
{
    public class UsesXml
    {
        public XmlDocument Make()
        {
            var doc = new XmlDocument();
            return doc;
        }
    }
}
