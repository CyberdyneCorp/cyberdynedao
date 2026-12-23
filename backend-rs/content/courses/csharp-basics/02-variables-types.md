# Variables & types

C# is **statically typed**: every variable has a type known at compile time.
You can write the type, or let the compiler infer it with `var`.

```csharp
int age = 30;
double precise = 3.14159;
decimal money = 100.50m;     // m suffix — exact, for currency
bool isActive = true;
char letter = 'A';
string name = "Alice";

var number = 42;             // inferred as int
var text = "Hello";          // inferred as string
```

## The core numeric types

| C# type | .NET type | Size | Notes |
|---------|-----------|------|-------|
| `int` | Int32 | 4 bytes | the default integer |
| `long` | Int64 | 8 bytes | big integers |
| `float` | Single | 4 bytes | ~7 digits |
| `double` | Double | 8 bytes | ~15 digits, default real |
| `decimal` | Decimal | 16 bytes | ~28 digits — money, no rounding error |
| `bool` | Boolean | 1 byte | `true` / `false` |
| `char` | Char | 2 bytes | one Unicode character |

## Value vs. reference types

`int`, `double`, `bool`, `struct` are **value types** — the variable holds the
data. `string`, arrays, and `class` instances are **reference types** — the
variable holds a reference to data on the heap. Assigning a value type copies
it; assigning a reference copies the pointer.

## Null safety

With **nullable reference types** (C# 8+) the compiler tracks what may be null.
A `?` marks a type as nullable:

```csharp
int? maybe = null;                 // nullable value type
string? nickname = null;           // nullable reference

int value = maybe ?? 0;            // ?? supplies a default when null
int? len = nickname?.Length;       // ?. short-circuits to null
```

## Constants and string interpolation

```csharp
const double Pi = 3.14159;         // compile-time constant
string who = "Ada";
Console.WriteLine($"Hello, {who}! Pi is about {Pi:F2}");  // $ = interpolation
```

**Next:** making decisions and repeating work.
