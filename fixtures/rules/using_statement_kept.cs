// rules: ConvertToUsingDeclaration IDE0063
using System.IO;

public class Streams
{
    public void Write()
    {
        using (var stream = new MemoryStream()) //~ ConvertToUsingDeclaration IDE0063
        {
            stream.WriteByte(1);
            stream.Flush();
        }
    }
}
