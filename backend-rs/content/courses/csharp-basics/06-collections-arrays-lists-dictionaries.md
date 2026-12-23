# Collections: arrays, lists & dictionaries

## Arrays — fixed size

```csharp
int[] numbers = new int[5];           // five zeros
int[] primes  = { 2, 3, 5, 7, 11 };   // initialised
int[] more    = [13, 17, 19];         // collection expression (C# 12)

numbers[0] = 10;
int first  = primes[0];
int length = primes.Length;

Array.Sort(numbers);
bool any = Array.Exists(primes, x => x > 10);
```

## `List<T>` — the everyday resizable list

```csharp
using System.Collections.Generic;

List<string> names = new() { "Alice", "Bob" };   // target-typed new (C# 9)
names.Add("Charlie");
names.AddRange(["Dana", "Eve"]);
names.Insert(0, "First");
names.Remove("Bob");
names.RemoveAll(n => n.StartsWith("A"));

bool has = names.Contains("Charlie");
string? found = names.Find(n => n.Length > 5);
int n = names.Count;
```

## `Dictionary<TKey, TValue>` — look-ups by key

```csharp
Dictionary<string, int> ages = new()
{
    ["Alice"] = 30,
    ["Bob"]   = 25,
};

ages.Add("Charlie", 35);
ages["Alice"] = 31;                    // update

if (ages.TryGetValue("Dana", out int danaAge))   // safe lookup, no throw
    Console.WriteLine(danaAge);

foreach (var (name, age) in ages)      // deconstruction
    Console.WriteLine($"{name}: {age}");
```

## Picking a collection

| Need | Use |
|------|-----|
| fixed-size, fast index | `int[]` |
| ordered, resizable | `List<T>` |
| key → value lookup | `Dictionary<K,V>` |
| unique items / set math | `HashSet<T>` |
| FIFO / LIFO | `Queue<T>` / `Stack<T>` |

**Next:** packaging logic into methods.
