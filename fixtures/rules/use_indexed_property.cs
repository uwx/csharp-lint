// rules: UseIndexedProperty
using ComTest;
namespace F;
public class A
{
    public object M(IWorksheet sheet) => sheet.get_Range("A1", "B2"); //~ UseIndexedProperty
    public void S(IWorksheet sheet) => sheet.set_Range("A1", "B2", 1); //~ UseIndexedProperty
}
