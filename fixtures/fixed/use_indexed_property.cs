// rules: UseIndexedProperty
using ComTest;
namespace F;
public class A
{
    public object M(IWorksheet sheet) => sheet.Range["A1", "B2"];
    public void S(IWorksheet sheet) => sheet.Range["A1", "B2"] = 1;
}
