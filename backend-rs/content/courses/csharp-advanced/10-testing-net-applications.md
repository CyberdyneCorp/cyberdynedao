# Testing .NET applications

## Unit tests with xUnit

**xUnit** is the de-facto test framework. `[Fact]` is a single test;
`[Theory]` + `[InlineData]` runs the same test over many inputs:

```csharp
using Xunit;

public class CalculatorTests
{
    [Fact]
    public void Add_returns_sum()
    {
        var calc = new Calculator();
        Assert.Equal(5, calc.Add(2, 3));
    }

    [Theory]
    [InlineData(2, 3, 5)]
    [InlineData(-1, 1, 0)]
    [InlineData(0, 0, 0)]
    public void Add_various(int a, int b, int expected)
        => Assert.Equal(expected, new Calculator().Add(a, b));
}
```

Run them with `dotnet test`. A good test follows **Arrange-Act-Assert**.

## Mocking dependencies with Moq

To test a class in isolation, replace its dependencies with **mocks** —
fakes you program and verify:

```csharp
using Moq;

[Fact]
public async Task GetUser_reads_from_repository()
{
    var repo = new Mock<IUserRepository>();
    repo.Setup(r => r.GetByIdAsync(1))
        .ReturnsAsync(new User { Id = 1, Name = "Alice" });

    var service = new UserService(repo.Object);

    var user = await service.GetByIdAsync(1);

    Assert.Equal("Alice", user!.Name);
    repo.Verify(r => r.GetByIdAsync(1), Times.Once);   // it was called exactly once
}
```

This is exactly why DI (depending on `IUserRepository`, not a concrete class)
makes code testable.

## Integration tests with WebApplicationFactory

For an ASP.NET Core app, spin up the whole pipeline in-memory and hit it with a
real `HttpClient` — no network, no port:

```csharp
public class UsersApiTests : IClassFixture<WebApplicationFactory<Program>>
{
    private readonly HttpClient _client;
    public UsersApiTests(WebApplicationFactory<Program> f) => _client = f.CreateClient();

    [Fact]
    public async Task GET_users_succeeds()
    {
        var resp = await _client.GetAsync("/api/users");
        resp.EnsureSuccessStatusCode();
    }
}
```

> Pyramid of tests: many fast **unit** tests, fewer **integration** tests across
> components, and a thin top of end-to-end tests. Test behaviour, not
> implementation details.

**Next:** patterns and the modern language features that tie it together.
