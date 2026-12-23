# LINQ

**Language Integrated Query** brings SQL-like querying to any
`IEnumerable<T>` — in-memory collections, databases (via EF Core), XML, more.
Two equivalent syntaxes:

```csharp
using System.Linq;
List<int> nums = [1, 2, 3, 4, 5, 6, 7, 8, 9, 10];

// Query syntax
var evensQ = from n in nums
             where n % 2 == 0
             orderby n descending
             select n;

// Method syntax (more common) — a chain of extension methods + lambdas
var evensM = nums.Where(n => n % 2 == 0)
                 .OrderByDescending(n => n)
                 .ToList();
```

## The operators you'll use constantly

```csharp
nums.Where(n => n > 5);          // filter
nums.Select(n => n * 2);         // transform (map)
nums.First(n => n > 3);          // first match (throws if none)
nums.FirstOrDefault(n => n > 99);// first match or default
nums.Any(n => n > 5);            // does any match?
nums.All(n => n > 0);            // do all match?
nums.Count(n => n % 2 == 0);     // count matches
nums.Sum();  nums.Average();  nums.Min();  nums.Max();
nums.Distinct();  nums.Take(3);  nums.Skip(3);  nums.OrderBy(n => n);
```

## Grouping, joining, flattening

```csharp
// Group people by age -> IGrouping<int, Person>
var byAge = people.GroupBy(p => p.Age);
foreach (var g in byAge)
    Console.WriteLine($"{g.Key}: {string.Join(", ", g.Select(p => p.Name))}");

// Join two sequences on a key
var rows = customers.Join(orders,
    c => c.Id, o => o.CustomerId,
    (c, o) => new { c.Name, o.Total });

// Flatten nested collections
var allItems = customers.SelectMany(c => c.Orders);
```

## Deferred execution — the gotcha

A LINQ query is a *recipe*, not a result. It runs only when you enumerate it
(`foreach`, `.ToList()`, `.Count()`). So this re-runs the query each time:

```csharp
var q = nums.Where(n => n > 5);   // nothing happens yet
var list = q.ToList();            // NOW it executes
```

Call `.ToList()` / `.ToArray()` to **materialise** when you need a stable
snapshot or will iterate more than once.

**Next:** functions as values — delegates, lambdas and events.
