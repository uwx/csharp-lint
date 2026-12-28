// rules: CS9018 CS9019 CS9020 CS9021 CS9022 CS9201
public struct Inner { public int X, Y; }

public struct Outer
{
    public int A;
    public int B { get; set; }
    public Inner C;

    public Outer(int a)
    {
        A = a;
        C.X = 1;
        C.Y = 2;
        if (a > 1)
            return;
        B = 1;
    }

    public Outer(long a)
    {
        _ = A;
        _ = B;
        (A, B) = (1, 2);
        C = default;
    }

    public Outer(char a)
    {
        C.X = 1;
        _ = C.Y;
        while (true)
        {
            A = 1;
            if (a > 'b')
                break;
        }
        B = 1;
    }

    public Outer(string a)
    {
        A = 1;
        Reset();
    }

    public Outer(byte a) : this() { }

    public void Reset() { }
}

public ref struct Reference
{
    public ref int Target;

    public Reference(int a) { Target = a; }

    public Reference(ref int a) { Target = ref a; Target = 1; }
}
