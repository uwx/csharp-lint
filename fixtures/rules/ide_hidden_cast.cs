// rules: IDE0221
class Base { }
class Derived : Base { }

class Castable
{
    public static explicit operator Base(Castable c) => new Base();
}

class Hidden
{
    void F()
    {
        var v = (Derived)new Castable(); //~ IDE0221
        var w = (Derived)(Base)new Castable();
        System.Console.WriteLine(v + w);
    }
}
