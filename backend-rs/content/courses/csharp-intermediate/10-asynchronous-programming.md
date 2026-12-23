# Asynchronous programming

I/O — network calls, disk, databases — is slow. **async/await** lets a method
*await* a slow operation without blocking the thread, so your app stays
responsive and scales.

```csharp
using System.Threading.Tasks;

public async Task<string> FetchAsync(string url)
{
    using HttpClient client = new();
    string body = await client.GetStringAsync(url);   // yields the thread while waiting
    return body;
}
```

- A method marked **`async`** returns a `Task` (or `Task<T>`, or `ValueTask`).
- **`await`** unwraps the result when the awaited task completes, resuming the
  method where it left off.
- `Task` is "a promise of future work"; `Task<T>` carries a result.

```mermaid
flowchart LR
  A[caller] -->|await FetchAsync| B[I/O starts]
  B -.thread freed.-> C[other work runs]
  B ==>|I/O done| D[method resumes, returns]
```

## Sequential vs. concurrent

Awaiting one after another is sequential. To run independent work **at the same
time**, start the tasks first, then await them together:

```csharp
// Sequential — total time = t1 + t2
var a = await FetchAsync("url1");
var b = await FetchAsync("url2");

// Concurrent — total time ~= max(t1, t2)
Task<string> t1 = FetchAsync("url1");
Task<string> t2 = FetchAsync("url2");
string[] both = await Task.WhenAll(t1, t2);
```

`Task.WhenAny` completes when the *first* task finishes — useful for timeouts.

## Cancellation

Pass a `CancellationToken` so long work can be stopped cooperatively:

```csharp
public async Task WorkAsync(CancellationToken ct)
{
    for (int i = 0; i < 100; i++)
    {
        ct.ThrowIfCancellationRequested();
        await Task.Delay(100, ct);
    }
}

using var cts = new CancellationTokenSource(TimeSpan.FromSeconds(5));
try { await WorkAsync(cts.Token); }
catch (OperationCanceledException) { Console.WriteLine("cancelled"); }
```

> Golden rule: **async all the way down** — `await` async calls rather than
> blocking on `.Result` or `.Wait()`, which can deadlock. The Advanced course
> covers `ValueTask`, async streams and `ConfigureAwait`.

**Next:** moving data in and out — files and JSON.
