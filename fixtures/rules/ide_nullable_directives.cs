// rules: IDE0240 IDE0241
#nullable enable
public class First { public string? Name; }
#nullable enable //~ IDE0240
public class Second { public string? Name; }
#nullable disable //~ IDE0241
public enum Third { A }
