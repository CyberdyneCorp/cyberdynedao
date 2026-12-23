# Optionals: Swift's nil-safety

A value that might be missing has an **Optional** type (`T?`). The compiler
forces you to handle the `nil` case, so you can't accidentally use a missing
value.

```swift
var nickname: String? = nil      // might hold a String, might be nil
nickname = "Ada"
```

## Unwrapping safely

```swift
if let name = nickname {
    print("Hi \(name)")          // runs only if non-nil
}

guard let name = nickname else { return }   // early-exit if nil
print(name)                                  // name is non-optional here

let shown = nickname ?? "Guest"  // ?? supplies a default
```

Optional chaining stops at the first `nil`: `user?.profile?.email`. Avoid
force-unwrap (`name!`) — it crashes if `nil`.

**Next:** control flow, functions, and closures.
