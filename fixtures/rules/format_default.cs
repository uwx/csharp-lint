// rules: IDE0055
using System;
using System.Collections.Generic;

namespace Fixtures.Formatting
{
  /// <summary> //~ IDE0055
  /// Indented by two. //~ IDE0055
  /// </summary>
  public class Shapes<T> :Base where T:class { //~ IDE0055
    private int  value=1; //~ IDE0055
    public int Value { get; set; } //~ IDE0055
    public int Other //~ IDE0055
    { //~ IDE0055
      get {return value;} //~ IDE0055
      set => this.value = value; //~ IDE0055
    } //~ IDE0055

    public void Calls ( int a,int b ) //~ IDE0055
    { //~ IDE0055
        if(a>b) //~ IDE0055
        { //~ IDE0055
            Calls( b , a ); //~ IDE0055
        } else { //~ IDE0055
            Calls(b,a); //~ IDE0055
        } //~ IDE0055
        for(int i=0;i<a;i++) { b +=i; } //~ IDE0055
        switch (a) //~ IDE0055
        { //~ IDE0055
        case 1: b = 2; break; //~ IDE0055
        case 2: //~ IDE0055
        { //~ IDE0055
            b = 3; //~ IDE0055
            break; //~ IDE0055
        } //~ IDE0055
        default: //~ IDE0055
                b=(int) 4L; //~ IDE0055
                break; //~ IDE0055
        } //~ IDE0055
    // A comment that is too far left. //~ IDE0055
        var list = new List<int> {1,2, 3}; //~ IDE0055
        var item = new Shapes<T> //~ IDE0055
        { value = 1, Value = 2 //~ IDE0055
        }; //~ IDE0055
        int[] table = { //~ IDE0055
            1,  2,
            10, 20,
        };
        Action<int> action = x=> //~ IDE0055
        { //~ IDE0055
            Calls(x , -x); //~ IDE0055
        }; //~ IDE0055
        var text = b switch { 1=>"a", _ => "b" }; //~ IDE0055
        while (a > 0) //~ IDE0055
        a--; //~ IDE0055
        try { a++; } catch { } //~ IDE0055
      again: //~ IDE0055
        if (a > 1) goto again; //~ IDE0055
#pragma warning disable format
        a   =   b;
#pragma warning restore format
      }

    #if DEBUG //~ IDE0055
    #region Debug //~ IDE0055
    public int Debug=>1; //~ IDE0055
    #endregion //~ IDE0055
    #endif //~ IDE0055
  } //~ IDE0055

  public class Base { } //~ IDE0055

  public enum Kind { One,Two, Three } //~ IDE0055
}
