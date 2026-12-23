# Exception handling

When something fails, C# **throws an exception** — an object describing the
error that unwinds the call stack until something **catches** it.

```csharp
try
{
    int x = int.Parse("not a number");   // throws FormatException
}
catch (FormatException ex)
{
    Console.WriteLine($"bad input: {ex.Message}");
}
catch (Exception ex)                     // catch-all — put it last
{
    Console.WriteLine($"unexpected: {ex.Message}");
    throw;                               // re-throw, preserving the stack trace
}
finally
{
    Console.WriteLine("always runs — cleanup goes here");
}
```

Catch the **most specific** exception types first; a bare `catch (Exception)`
last. `throw;` (no argument) rethrows while keeping the original stack trace —
`throw ex;` would reset it.

## Throwing your own

```csharp
public void SetAge(int age)
{
    if (age < 0)
        throw new ArgumentOutOfRangeException(nameof(age), "age cannot be negative");
}
```

Modern guard helpers make common checks one-liners:

```csharp
ArgumentNullException.ThrowIfNull(input);
ArgumentException.ThrowIfNullOrEmpty(name);
```

## `using` — deterministic cleanup

Types holding unmanaged resources (files, sockets, DB connections) implement
`IDisposable`. A `using` declaration disposes them automatically when the scope
ends — even if an exception is thrown:

```csharp
using StreamReader reader = new("data.txt");
string text = reader.ReadToEnd();
// reader.Dispose() runs here, guaranteed
```

> Use exceptions for the *exceptional* — not for ordinary control flow. For
> "might fail" parsing, prefer the `TryParse` pattern you saw with methods.

**Next:** check your knowledge.
