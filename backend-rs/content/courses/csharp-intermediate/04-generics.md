# Generics

**Generics** let you write a type or method parameterised by *another* type —
type-safe and without boxing. `List<T>` and `Dictionary<K,V>` are generic; you
can write your own.

```csharp
public class Repository<T>
{
    private readonly List<T> _items = new();
    public void Add(T item) => _items.Add(item);
    public T? Get(int i) => i < _items.Count ? _items[i] : default;
    public IEnumerable<T> All() => _items;
}

var people = new Repository<Person>();
people.Add(new Person("Ada", 36));   // T is Person — fully type-checked
```

## Generic methods

```csharp
public T Max<T>(T a, T b) where T : IComparable<T>
    => a.CompareTo(b) > 0 ? a : b;

int big = Max(3, 7);                  // T inferred as int
```

## Constraints — `where`

Constraints tell the compiler what `T` is allowed to be, unlocking operations
on it:

```csharp
public class Factory<T>
    where T : class, new()            // reference type with a parameterless ctor
{
    public T Create() => new T();
}
```

| Constraint | Means |
|------------|-------|
| `where T : class` | T is a reference type |
| `where T : struct` | T is a value type |
| `where T : new()` | T has a public parameterless constructor |
| `where T : IComparable<T>` | T implements that interface |
| `where T : notnull` | T is non-nullable |

## Variance (a peek)

`out` makes a generic interface **covariant** (producer), `in` makes it
**contravariant** (consumer) — which is why an `IEnumerable<Dog>` is usable as
`IEnumerable<Animal>`:

```csharp
public interface IProducer<out T> { T Produce(); }
public interface IConsumer<in T> { void Consume(T item); }
```

**Next:** querying data fluently — LINQ.
