# Concurrency: async/await

Modern Swift expresses asynchronous work with `async`/`await` — code that reads
top-to-bottom but doesn't block the thread.

```swift
func fetchUser() async throws -> User {
    let (data, _) = try await URLSession.shared.data(from: url)
    return try JSONDecoder().decode(User.self, from: data)
}

// call it from an async context:
Task {
    let user = try await fetchUser()
    print(user.name)
}
```

- `await` suspends until the result is ready, freeing the thread meanwhile.
- `Task { }` starts asynchronous work from sync code.
- Run independent work in parallel with `async let`:

```swift
async let a = fetchA()
async let b = fetchB()
let both = try await (a, b)   // both run concurrently
```

**actors** protect shared mutable state from data races — the next thing to
explore.

**Next:** test what you've learned.
