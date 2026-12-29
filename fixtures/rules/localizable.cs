// rules: LocalizableElement
using System;
using System.ComponentModel;

class LocalizableTest
{
    void Show([Localizable(true)] string text) => Console.WriteLine(text);
    void Hidden([Localizable(false)] string text) => Console.WriteLine(text);
    void Plain(string text) => Console.WriteLine(text);

    [Localizable(true)]
    public string Caption { get; set; } = "";

    void M()
    {
        Console.WriteLine("Hello"); //~ LocalizableElement
        Console.WriteLine("With {0}", 1); //~ LocalizableElement
        Console.WriteLine(@"Verbatim");
        Console.WriteLine("123");
        Console.WriteLine("Hello" + " world");
        Show("Shown"); //~ LocalizableElement
        Hidden("Hidden");
        Plain("Not shown");
        var formatted = string.Format("Hello {0}", 1);
        Caption = "Title"; //~ LocalizableElement
    }
}
