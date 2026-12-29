// rules: UnusedNullableDirective
#nullable enable
public class First { public string? Name; }
#nullable enable //~ UnusedNullableDirective
public class Second { public string? Name; }
