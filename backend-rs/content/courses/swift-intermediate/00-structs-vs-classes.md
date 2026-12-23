# Structs vs classes

Both bundle data and behaviour, but they differ in a way that shapes Swift
design:

| | `struct` | `class` |
|--|----------|---------|
| Semantics | **value** (copied) | **reference** (shared) |
| Identity | none | `===` identity |
| Inheritance | no | yes |

```swift
struct Point { var x = 0; var y = 0 }
var a = Point(x: 1, y: 2)
var b = a          // a COPY
b.x = 99           // a.x is still 1

class Counter { var n = 0 }
let c1 = Counter()
let c2 = c1        // same instance
c2.n = 5           // c1.n is also 5
```

Swift favours **structs** (predictable, no shared-mutable-state bugs). A method
that mutates a struct's own properties must be marked `mutating`. Reach for a
`class` when you need shared identity or inheritance.

**Next:** protocols.
