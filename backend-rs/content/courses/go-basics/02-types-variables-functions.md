# Types, variables & functions

```go
var count int = 42      // explicit
ratio := 3.14           // inferred (float64)
const Max = 100
```

Every type has a **zero value** (`0`, `""`, `false`, `nil`) — variables are
never uninitialised.

## Functions and multiple returns

Go functions can return several values — the idiom for "result + error":

```go
func divide(a, b int) (int, error) {
    if b == 0 {
        return 0, fmt.Errorf("divide by zero")
    }
    return a / b, nil
}

q, err := divide(10, 2)
if err != nil {
    // handle it
}
```

You handle errors explicitly with `if err != nil` rather than exceptions —
verbose but very clear.

**Next:** control flow and Go's core data structures.
