# Control flow & pattern matching

## if / else and the ternary

```csharp
if (age >= 18)
    Console.WriteLine("Adult");
else if (age >= 13)
    Console.WriteLine("Teenager");
else
    Console.WriteLine("Child");

string status = age >= 18 ? "Adult" : "Minor";   // ternary
```

## switch — statement and expression

The classic `switch` statement still works, but modern C# prefers the **switch
expression**, which *returns* a value and is exhaustive (`_` is the default):

```csharp
string dayName = dayOfWeek switch
{
    1 => "Monday",
    2 => "Tuesday",
    6 or 7 => "Weekend",
    _ => "Invalid",
};
```

## Pattern matching

`is` tests a value and can bind it to a new variable in one step. Switch
expressions can match on type, with `when` guards for extra conditions:

```csharp
if (obj is string s)
    Console.WriteLine($"a string of length {s.Length}");

string Describe(object o) => o switch
{
    int n when n > 0 => "positive integer",
    int        => "non-positive integer",
    string str   => $"string: {str}",
    null         => "null",
    _            => "something else",
};
```

## Loops

```csharp
for (int i = 0; i < 5; i++)        // count-controlled
    Console.WriteLine(i);

foreach (var name in names)        // over a collection
    Console.WriteLine(name);

int count = 0;
while (count < 5) count++;         // condition first

do { count--; } while (count > 0); // body runs at least once
```

`break` leaves a loop immediately; `continue` skips to the next iteration:

```csharp
for (int i = 0; i < 10; i++)
{
    if (i == 3) continue;          // skip 3
    if (i == 7) break;             // stop at 7
    Console.WriteLine(i);
}
```

**Next:** storing many values — collections.
