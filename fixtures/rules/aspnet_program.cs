// rules: ASP0014 ASP0018 ASP0027
using Microsoft.AspNetCore.Builder;
var builder = WebApplication.CreateBuilder(args);
var app = builder.Build();
app.MapGet("/{x}", () => ""); //~ ASP0018
app.UseRouting();
app.UseEndpoints(e => { e.MapGet("/", () => ""); }); //~ ASP0014
app.Run();
public partial class Program { } //~ ASP0027
