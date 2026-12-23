# Records & value equality

A **record** (C# 9+) is a reference type built for **immutable data**. One line
gives you a constructor, properties, value-based equality, a readable
`ToString`, and deconstruction:

```csharp
public record Person(string Name, int Age);     // positional record

var a = new Person("Alice", 30);
var b = new Person("Alice", 30);

Console.WriteLine(a == b);          // True — compares VALUES, not references
Console.WriteLine(a);               // Person { Name = Alice, Age = 30 }
```

Compare that to a `class`, where `a == b` would be `False` (different objects).

## Non-destructive mutation: `with`

Records are immutable by default; `with` makes a **copy** with some properties
changed:

```csharp
var older = a with { Age = 31 };    // a is unchanged; older is a new record
```

## Deconstruction and extra members

```csharp
var (name, age) = a;                // pulls the positional values out

public record Employee(string Name, string Dept)
{
    public string Title => $"{Name} — {Dept}";   // add computed members too
}
```

A `record struct` (C# 10) gives the same value semantics as a *value* type:

```csharp
public readonly record struct Point(int X, int Y);
```

> Reach for a **record** for DTOs, API models, events and any "bag of values"
> where equality should mean "same contents". Use a **class** when identity and
> mutable state matter.

**Next:** writing one piece of code that works for many types — generics.
