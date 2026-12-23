# Delegates, lambdas & events

A **delegate** is a type-safe reference to a method — a function you can store
in a variable and pass around. A **lambda** (`=>`) is an inline function.

```csharp
public delegate int MathOp(int a, int b);

MathOp add = (a, b) => a + b;
MathOp mul = (a, b) => a * b;
Console.WriteLine(add(2, 3));      // 5
```

## You rarely declare your own — use the built-ins

```csharp
Func<int, int, int> sum   = (a, b) => a + b;   // takes ints, returns int
Action<string>      print = msg => Console.WriteLine(msg);  // returns void
Predicate<int>      isEven = n => n % 2 == 0;  // returns bool
```

`Func<...,TResult>` returns a value, `Action<...>` returns nothing, `Predicate<T>`
is a bool test. These power LINQ — `Where` takes a `Func<T,bool>`.

## Events — the publish/subscribe pattern

An **event** is a delegate a class exposes for others to subscribe to. The
class raises it; subscribers react. It's the basis of UI clicks, message
handling, and decoupled notifications.

```csharp
public class Button
{
    public event EventHandler? Clicked;          // the event

    public void Press() => Clicked?.Invoke(this, EventArgs.Empty);  // raise it
}

var b = new Button();
b.Clicked += (sender, e) => Console.WriteLine("clicked!");   // subscribe
b.Clicked += OnClick;
b.Press();                                        // fires both handlers
b.Clicked -= OnClick;                             // unsubscribe

void OnClick(object? sender, EventArgs e) => Console.WriteLine("handler 2");
```

The `?.Invoke` guards against raising an event with **no** subscribers (which
would be null). Custom event data subclasses `EventArgs` and is delivered via
`EventHandler<TArgs>`.

**Next:** doing work without blocking — async/await.
