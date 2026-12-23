# Middleware, auth & cross-cutting concerns

Every request flows through a **pipeline** of **middleware** — each component
can inspect the request, short-circuit it, or pass it to the `next` one and then
act on the response. Order matters.

```mermaid
flowchart LR
  R[request] --> M1[Exception handler] --> M2[HTTPS redirect] --> M3[Auth] --> E[endpoint]
  E --> M3 --> M2 --> M1 --> P[response]
```

```csharp
app.UseExceptionHandler("/error");
app.UseHttpsRedirection();
app.UseAuthentication();          // who are you?
app.UseAuthorization();           // are you allowed?
app.MapControllers();
```

## Writing custom middleware

A middleware is a class with an `InvokeAsync(HttpContext, ...)` that calls
`_next`. This one times every request:

```csharp
public class RequestTimingMiddleware
{
    private readonly RequestDelegate _next;
    private readonly ILogger<RequestTimingMiddleware> _log;

    public RequestTimingMiddleware(RequestDelegate next, ILogger<RequestTimingMiddleware> log)
        => (_next, _log) = (next, log);

    public async Task InvokeAsync(HttpContext ctx)
    {
        var sw = Stopwatch.StartNew();
        try { await _next(ctx); }                  // run the rest of the pipeline
        finally
        {
            sw.Stop();
            _log.LogInformation("{Method} {Path} -> {Status} in {Ms}ms",
                ctx.Request.Method, ctx.Request.Path, ctx.Response.StatusCode,
                sw.ElapsedMilliseconds);
        }
    }
}

app.UseMiddleware<RequestTimingMiddleware>();
```

A centralised **exception-handling** middleware turns thrown exceptions into
clean JSON error responses — so controllers don't each repeat try/catch.

## Authentication & authorization

`UseAuthentication` establishes *who* the caller is (e.g. from a **JWT** bearer
token); `UseAuthorization` enforces *what* they may do. Attributes gate
endpoints:

```csharp
builder.Services.AddAuthentication(JwtBearerDefaults.AuthenticationScheme)
    .AddJwtBearer(o => o.TokenValidationParameters = new()
    {
        ValidateIssuer = true, ValidateAudience = true,
        ValidateLifetime = true, ValidateIssuerSigningKey = true,
        ValidIssuer = config["Jwt:Issuer"],
        ValidAudience = config["Jwt:Audience"],
        IssuerSigningKey = new SymmetricSecurityKey(
            Encoding.UTF8.GetBytes(config["Jwt:Key"]!)),
    });

[Authorize(Roles = "Admin")]      // only admins
[HttpDelete("{id:int}")]
public async Task<IActionResult> Delete(int id) { /* ... */ }
```

Config and secrets come from `appsettings.json` + environment + the **Options
pattern** (`IOptions<T>`), keeping `Jwt:Key` out of code.

**Next:** making it fast and correct — advanced async & performance.
