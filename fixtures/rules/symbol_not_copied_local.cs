// rules: SymbolFromNotCopiedLocallyReferenceUsedWarning
using System.Xml;

namespace More
{
    public class UsesXml
    {
        public XmlDocument Make() //~ SymbolFromNotCopiedLocallyReferenceUsedWarning
        {
            var doc = new XmlDocument(); //~ SymbolFromNotCopiedLocallyReferenceUsedWarning
            return doc;
        }
    }
}
