// rules: UnusedNullableDirective
#nullable enable
public class First { public string? Name = ""; }
#nullable disable //~ UnusedNullableDirective
public enum Third { A }
