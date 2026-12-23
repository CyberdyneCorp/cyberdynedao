# Building a REST API with ASP.NET Core

`dotnet new webapi` scaffolds a web service. Everything is configured in
**`Program.cs`** using the minimal hosting model: register services on the
*builder*, then build the *app* and wire the request pipeline.

```csharp
var builder = WebApplication.CreateBuilder(args);

builder.Services.AddControllers();
builder.Services.AddEndpointsApiExplorer();
builder.Services.AddSwaggerGen();
builder.Services.AddScoped<IUserService, UserService>();

var app = builder.Build();

if (app.Environment.IsDevelopment())
{
    app.UseSwagger();
    app.UseSwaggerUI();
}

app.UseHttpsRedirection();
app.UseAuthorization();
app.MapControllers();

app.Run();
```

## Controllers

A controller groups related endpoints. Attributes map HTTP verbs and routes;
the framework injects services and binds request data:

```csharp
[ApiController]
[Route("api/[controller]")]                       // -> /api/users
public class UsersController : ControllerBase
{
    private readonly IUserService _users;
    public UsersController(IUserService users) => _users = users;

    [HttpGet]                                      // GET /api/users
    public async Task<ActionResult<IEnumerable<UserDto>>> GetAll()
        => Ok(await _users.GetAllAsync());

    [HttpGet("{id:int}")]                          // GET /api/users/42
    public async Task<ActionResult<UserDto>> Get(int id)
    {
        var u = await _users.GetByIdAsync(id);
        return u is null ? NotFound() : Ok(u);
    }

    [HttpPost]                                     // POST /api/users
    public async Task<ActionResult<UserDto>> Create([FromBody] CreateUserDto dto)
    {
        var u = await _users.CreateAsync(dto);
        return CreatedAtAction(nameof(Get), new { id = u.Id }, u);  // 201 + Location
    }
}
```

Helpers like `Ok()`, `NotFound()`, `CreatedAtAction()` return the right status
codes. `[FromBody]`, `[FromQuery]`, `[FromRoute]` say where to bind data from.

## Minimal APIs

For small services you can skip controllers and map endpoints directly —
dependencies are just lambda parameters:

```csharp
var users = app.MapGroup("/api/users");

users.MapGet("/", (IUserService s) => s.GetAllAsync());
users.MapGet("/{id:int}", async (int id, IUserService s) =>
    await s.GetByIdAsync(id) is { } u ? Results.Ok(u) : Results.NotFound());
users.MapPost("/", async (CreateUserDto dto, IUserService s) =>
{
    var u = await s.CreateAsync(dto);
    return Results.Created($"/api/users/{u.Id}", u);
});
```

**Next:** persisting data with Entity Framework Core.
