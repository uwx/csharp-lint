// rules: LocalizableElement
using System;
using System.ComponentModel;

class NotLocalizable
{
    void Show([Localizable(true)] string text) => Console.WriteLine(text);

    void M()
    {
        Console.WriteLine("Hello");
        Show("Shown");
    }
}
