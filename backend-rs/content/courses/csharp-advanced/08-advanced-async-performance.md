# Advanced async & performance

## ValueTask — skip the allocation on the hot path

Every `Task` is a heap allocation. For a method that *often* completes
synchronously (e.g. a cache hit), `ValueTask<T>` avoids that allocation:

```csharp
public ValueTask<int> GetAsync(string key)
    => _cache.TryGetValue(key, out var v)
        ? new ValueTask<int>(v)                 // synchronous, no allocation
        : new ValueTask<int>(LoadAsync(key));   // falls back to a real Task
```

Use `ValueTask` only for high-frequency methods, and await it **once**.

## Async streams

`IAsyncEnumerable<T>` streams items as they become available — `await foreach`
consumes them without buffering everything:

```csharp
public async IAsyncEnumerable<int> ReadAsync()
{
    for (int i = 0; i < 10; i++) { await Task.Delay(50); yield return i; }
}

await foreach (var n in ReadAsync())
    Console.WriteLine(n);
```

## Deadlocks and ConfigureAwait

Blocking on async code — `.Result` / `.Wait()` — can **deadlock** when the
continuation needs a context the blocked thread holds. Don't block; await. In
libraries, `ConfigureAwait(false)` says "I don't need the original context",
avoiding the trap and reducing overhead:

```csharp
string body = await client.GetStringAsync(url).ConfigureAwait(false);
```

## Spans and allocation awareness

The GC is fast, but allocations add up in hot paths. `Span<T>` /
`ReadOnlySpan<T>` give a typed window over memory — array, stack, or string —
with **no copy**:

```csharp
ReadOnlySpan<char> s = "2026-06-09";
ReadOnlySpan<char> year = s[..4];      // "2026" — no substring allocation
int y = int.Parse(year);
```

> Performance order of attack: don't block threads (async I/O), don't allocate
> in tight loops (reuse buffers, `Span`), and **measure** with BenchmarkDotNet
> before optimising. Correct-and-clear first; fast where it's proven to matter.

**Next:** proving it works — testing.
