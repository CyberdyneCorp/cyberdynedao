# Design patterns & modern C#

## A few patterns you'll meet constantly

**Singleton** — one shared instance (though DI's `AddSingleton` is the idiomatic
way now):

```csharp
public sealed class Config
{
    private static readonly Lazy<Config> _i = new(() => new Config());
    public static Config Instance => _i.Value;
    private Config() { }
}
```

**Factory** — centralise object creation behind a method:

```csharp
public class VehicleFactory
{
    public IVehicle Create(string kind) => kind switch
    {
        "car" => new Car(),
        "bike" => new Motorcycle(),
        _ => throw new ArgumentException($"unknown: {kind}"),
    };
}
```

**Builder** — assemble a complex object step by step with a fluent chain:

```csharp
var email = new EmailBuilder()
    .To("user@acme.com")
    .Subject("Hi")
    .Body("Welcome")
    .Build();
```

**Repository** (you've used it) abstracts data access behind an interface so the
domain doesn't depend on EF Core directly.

## Modern language features worth adopting

```csharp
// File-scoped namespace (C# 10) — one less level of nesting:
namespace MyApp.Services;

// Primary constructor (C# 12) — parameters available across the class:
public class UserService(IUserRepository repo, ILogger<UserService> log)
{
    public Task<User?> GetAsync(int id) => repo.GetByIdAsync(id);
}

// Required members (C# 11) — must be set at construction:
public class Order
{
    public required string Sku { get; init; }
    public required decimal Total { get; init; }
}

// Pattern matching keeps branching declarative:
decimal Discount(Customer c) => c switch
{
    { Tier: "Gold", Years: > 5 } => 0.20m,
    { Tier: "Gold" }             => 0.10m,
    _                            => 0m,
};
```

And **nullable reference types** (`<Nullable>enable</Nullable>` in the
`.csproj`) make "can this be null?" a compile-time conversation — the single
biggest defence against `NullReferenceException`.

> You now have the arc: language → LINQ/async → DI, web APIs, EF Core,
> middleware, testing, and the patterns that organise it. That's a production
> .NET service.

**Next:** check your knowledge.
