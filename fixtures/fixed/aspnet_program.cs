// rules: ASP0014 ASP0018 ASP0027
using Microsoft.AspNetCore.Builder;
var builder = WebApplication.CreateBuilder(args);
var app = builder.Build();
app.MapGet("/{x}", (string x) => "");
app.UseRouting();
app.UseEndpoints(e => { e.MapGet("/", () => ""); });
app.Run();

