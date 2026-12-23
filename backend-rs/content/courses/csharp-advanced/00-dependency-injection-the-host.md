# Dependency injection & the host

**Dependency injection (DI)** means a class declares the services it needs in
its constructor, and a **container** supplies them. It's built into .NET and is
the backbone of every ASP.NET Core app.

```csharp
public interface IEmailService { Task SendAsync(string to, string body); }

public class SmtpEmailService : IEmailService
{
    public Task SendAsync(string to, string body) => Task.CompletedTask;
}

public class UserService
{
    private readonly IEmailService _email;
    public UserService(IEmailService email) => _email = email;   // injected
}
```

## Registering services

You map an interface to an implementation in a `ServiceCollection`, choosing a
**lifetime**:

```csharp
var services = new ServiceCollection();

services.AddSingleton<IEmailService, SmtpEmailService>();  // one for the app
services.AddScoped<IUserRepository, UserRepository>();     // one per request
services.AddTransient<IValidator, Validator>();            // new every time

var provider = services.BuildServiceProvider();
var users = provider.GetRequiredService<UserService>();
```

| Lifetime | One instance per | Typical use |
|----------|------------------|-------------|
| **Singleton** | whole application | caches, config, stateless helpers |
| **Scoped** | request (web) | DbContext, per-request work |
| **Transient** | every resolve | lightweight, stateless services |

## Why it matters

DI **inverts control**: `UserService` doesn't `new` its dependencies, so you
can swap `SmtpEmailService` for a fake in tests, or a different implementation
in production — without touching `UserService`. Loose coupling, by design.

> Pitfall: never inject a **scoped** service into a **singleton** — the scoped
> object would outlive its scope. The container will warn you in development.

**Next:** exposing it over HTTP — a REST API.
