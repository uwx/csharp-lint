// rules: BadListLineBreaks
enum E { A, B }
class C
{
    int M(int a, int b) => a switch
    {
        1 => a +
            b, _ => 1
    };
}
