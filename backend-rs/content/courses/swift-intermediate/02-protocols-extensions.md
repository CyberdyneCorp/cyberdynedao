# Protocols & extensions

A **protocol** is a contract of requirements a type can adopt — like an
interface.

```swift
protocol Describable {
    var summary: String { get }
}

struct Dog: Describable {
    var name: String
    var summary: String { "Dog named \(name)" }
}
```

## Protocol-oriented programming

**Extensions** add behaviour to existing types — even ones you don't own — and
can give protocols default implementations:

```swift
extension Describable {
    func announce() { print(summary) }   // free for every conformer
}

extension Int {
    var squared: Int { self * self }     // 5.squared == 25
}
```

This "compose with protocols + extensions" style is idiomatic Swift —
preferred over deep class hierarchies.

**Next:** concurrency with async/await.
