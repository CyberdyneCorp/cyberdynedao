# Data access with Entity Framework Core

**EF Core** is the standard ORM: you model tables as C# classes and query them
with LINQ — it generates the SQL. The hub is a **`DbContext`** exposing a
`DbSet<T>` per table.

```csharp
using Microsoft.EntityFrameworkCore;

public class User
{
    public int Id { get; set; }                    // convention: Id is the PK
    public string Name { get; set; } = "";
    public string Email { get; set; } = "";
    public List<Order> Orders { get; set; } = new();   // navigation property
}

public class AppDbContext : DbContext
{
    public DbSet<User> Users => Set<User>();
    public DbSet<Order> Orders => Set<Order>();

    public AppDbContext(DbContextOptions<AppDbContext> options) : base(options) { }

    protected override void OnModelCreating(ModelBuilder b)
    {
        b.Entity<User>(e =>
        {
            e.Property(x => x.Email).IsRequired().HasMaxLength(255);
            e.HasIndex(x => x.Email).IsUnique();
            e.HasMany(x => x.Orders).WithOne(o => o.User).HasForeignKey(o => o.UserId);
        });
    }
}
```

Register it (here scoped, as DbContext should be), pointing at a provider:

```csharp
builder.Services.AddDbContext<AppDbContext>(o =>
    o.UseSqlServer(builder.Configuration.GetConnectionString("Default")));
```

## Querying — it's just LINQ

```csharp
// Read — async, with related data eager-loaded
var users = await _db.Users
    .Include(u => u.Orders)            // JOIN in the generated SQL
    .Where(u => u.Email.EndsWith("@acme.com"))
    .OrderBy(u => u.Name)
    .ToListAsync();

var one = await _db.Users.FindAsync(id);   // by primary key

// Create / update / delete — staged, then committed in one SaveChanges
_db.Users.Add(new User { Name = "Ada", Email = "ada@acme.com" });
await _db.SaveChangesAsync();
```

`SaveChangesAsync` writes all pending changes in a single transaction. EF Core
**tracks** entities it loads, so editing a loaded object and calling
`SaveChangesAsync` issues the `UPDATE` for you.

## Migrations

Your C# model is the source of truth; **migrations** evolve the database schema
to match:

```bash
dotnet ef migrations add InitialCreate   # generate a migration from model changes
dotnet ef database update                # apply pending migrations to the DB
```

> Beware the **N+1** trap: lazy-loading `user.Orders` inside a loop fires one
> query per user. Use `.Include(...)` (or a projection with `.Select`) to fetch
> in one round trip.

**Next:** the request pipeline — middleware and auth.
