# Classes & objects

A **class** is a blueprint for objects. It bundles **data** (fields and
properties) with **behaviour** (methods).

```csharp
public class Person
{
    // Auto-implemented property — get/set with a hidden backing field.
    public string Name { get; set; }

    // Property with logic in the setter.
    private int _age;
    public int Age
    {
        get => _age;
        set => _age = value >= 0 ? value : throw new ArgumentException("age < 0");
    }

    // Init-only — settable only during construction (C# 9+).
    public string Id { get; init; }

    // Computed (read-only) property.
    public string Label => $"{Name} ({Age})";

    // Constructor.
    public Person(string name, int age)
    {
        Name = name;
        Age = age;
    }

    public void Greet() => Console.WriteLine($"Hi, I'm {Name}");
}

var p = new Person("Alice", 30) { Id = "P001" };   // object initialiser
p.Greet();
Console.WriteLine(p.Label);                         // Alice (30)
```

## Inheritance

A class can **inherit** from a base class, reusing and extending it. Mark a
method `virtual` to allow a subclass to `override` it — this is **polymorphism**:

```csharp
public class Animal
{
    public string Name { get; set; }
    public Animal(string name) => Name = name;
    public virtual void Speak() => Console.WriteLine("...");
}

public class Dog : Animal
{
    public Dog(string name) : base(name) { }       // call the base constructor
    public override void Speak() => Console.WriteLine("Woof!");
}

Animal a = new Dog("Rex");
a.Speak();                                          // Woof!  (runtime type wins)
```

## Abstract classes

An **abstract** class can't be instantiated and may leave members for
subclasses to implement:

```csharp
public abstract class Shape
{
    public abstract double Area { get; }            // no body — subclass must supply
}

public class Circle : Shape
{
    public double Radius { get; set; }
    public override double Area => Math.PI * Radius * Radius;
}
```

The four OOP pillars in one screen: **encapsulation** (properties guard fields),
**inheritance** (`Dog : Animal`), **polymorphism** (`override`), and
**abstraction** (`abstract`). Interfaces — the next level up — come in the
Intermediate course.

**Next:** dealing with things that go wrong.
