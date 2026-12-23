# Interfaces & abstraction

An **interface** is a contract: a list of members a type promises to provide,
with no implementation. It's how C# does polymorphism without inheritance — a
class can implement *many* interfaces.

```csharp
public interface IMovable
{
    int Speed { get; set; }
    void Move(int x, int y);

    void Stop() => Console.WriteLine("stopped");   // default impl (C# 8+)
}

public interface IDrawable
{
    void Draw();
}

public class Car : IMovable, IDrawable             // implement several
{
    public int Speed { get; set; }
    public void Move(int x, int y) => Console.WriteLine($"-> ({x},{y}) @ {Speed}");
    public void Draw() => Console.WriteLine("drawing car");
}
```

## Program to the interface

Depend on the interface, not the concrete type — code stays decoupled and
testable:

```csharp
void Relocate(IMovable thing) => thing.Move(10, 20);

Relocate(new Car { Speed = 60 });        // works for ANY IMovable
```

## Interface vs. abstract class

| | Interface | Abstract class |
|--|-----------|----------------|
| Multiple inheritance | yes — implement many | no — one base only |
| State (fields) | no | yes |
| Constructors | no | yes |
| Use when | "can do X" capability | shared base + partial implementation |

A common idiom: an interface (`IRepository`) for the contract, an abstract or
concrete class for shared plumbing. **Next:** records — concise data types.
