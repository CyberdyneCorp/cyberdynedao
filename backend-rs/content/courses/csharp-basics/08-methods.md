# Methods

A **method** is a named, reusable block. It has a return type (`void` if it
returns nothing), a name, and a parameter list.

```csharp
public int Add(int a, int b)
{
    return a + b;
}

public int Multiply(int a, int b) => a * b;   // expression-bodied (C# 6+)

public void Greet(string name) => Console.WriteLine($"Hi, {name}");
```

## Optional and named arguments

```csharp
public void Greet(string name, string greeting = "Hello")   // default value
    => Console.WriteLine($"{greeting}, {name}!");

Greet("Ada");                       // Hello, Ada!
Greet("Ada", "Welcome");            // Welcome, Ada!
Greet(greeting: "Hi", name: "Bob"); // named — order-independent
```

## `params` — a variable number of arguments

```csharp
public int Sum(params int[] values)
{
    int total = 0;
    foreach (var v in values) total += v;
    return total;
}

int t = Sum(1, 2, 3, 4, 5);         // 15
```

## ref and out

By default arguments pass **by value** (a copy). `ref` lets a method modify the
caller's variable; `out` returns extra values — the classic `Try...` pattern:

```csharp
void Double(ref int x) => x *= 2;
int num = 5;
Double(ref num);                    // num is now 10

if (int.TryParse("42", out int parsed))
    Console.WriteLine(parsed);      // 42
```

## Local functions

A method can declare a helper **inside** it — handy for recursion or to keep a
helper private to one method:

```csharp
public int Factorial(int n)
{
    int Fac(int x) => x <= 1 ? 1 : x * Fac(x - 1);
    return Fac(n);
}
```

**Next:** the heart of C# — classes and objects.
