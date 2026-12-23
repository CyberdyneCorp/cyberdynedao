# Interfaces & methods

You attach **methods** to your own types with a receiver:

```go
type Rect struct{ W, H int }

func (r Rect) Area() int { return r.W * r.H }
```

## Interfaces are satisfied implicitly

An **interface** lists method signatures. A type satisfies it just by having
those methods — no `implements` keyword:

```go
type Shape interface {
    Area() int
}

func describe(s Shape) { fmt.Println(s.Area()) }

describe(Rect{W: 3, H: 4})   // Rect is a Shape automatically
```

This "structural" typing keeps packages decoupled. The empty interface
`any` (alias for `interface{}`) holds any value.

**Next:** Go's signature feature — concurrency.
