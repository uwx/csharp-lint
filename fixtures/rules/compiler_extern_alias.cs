// rules: CS8020
extern alias Used;
extern alias Unused; //~ CS8020
public class Use
{
    public Used::N.T Field;
}
