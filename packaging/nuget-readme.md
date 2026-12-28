# csharp-lint

A native C# linter and autofixer that reports C# compiler, .NET SDK analyzer and
ReSharper rules under their original ids.

```sh
dotnet tool install -g csharp-lint
csharp-lint --diff    # show safe fixes
csharp-lint --fix     # apply them
```

`dotnet tool install` needs the .NET 10 SDK or newer. Supported platforms:
Windows x64, Linux x64, macOS arm64. Part of the rules are implemented so far;
`csharp-lint rules` lists them.
