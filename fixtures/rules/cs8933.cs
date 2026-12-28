// rules: CS8933
global using System.Text;

using System.Text; //~ CS8933

namespace More
{
    public class Builder
    {
        public StringBuilder Create() => new StringBuilder();
    }
}
