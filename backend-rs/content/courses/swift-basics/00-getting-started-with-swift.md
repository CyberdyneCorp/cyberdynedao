# Getting started with Swift

Swift is a safe, fast, expressive language — primarily for Apple platforms, but
also server-side. Types are inferred, so it reads cleanly.

```swift
let name = "Ada"        // constant (immutable) — prefer this
var age = 36            // variable (mutable)
let pi: Double = 3.14   // explicit type when you want it

print("\(name) is \(age)")   // string interpolation -> Ada is 36
```

- `let` vs `var`: reach for `let` by default; use `var` only when it changes.
- Types are inferred (`name` is a `String`) but you can annotate with `: Type`.
- No semicolons needed.

**Next:** optionals — Swift's headline safety feature.
