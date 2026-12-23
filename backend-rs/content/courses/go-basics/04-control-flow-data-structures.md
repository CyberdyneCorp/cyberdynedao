# Control flow & data structures

`for` is Go's only loop (it covers while too):

```go
for i := 0; i < 5; i++ { }      // classic
for x < 10 { x++ }              // "while"
for i, v := range items { }     // iterate

if n := compute(); n > 0 { }    // if with a short statement
switch day { case "sat", "sun": ... }
```

## Structs, slices, maps

```go
type Point struct{ X, Y int }
p := Point{X: 1, Y: 2}

nums := []int{1, 2, 3}          // slice (dynamic array)
nums = append(nums, 4)

ages := map[string]int{"Ada": 36}
ages["Bob"] = 40
v, ok := ages["Ada"]            // ok = whether the key existed
```

Slices and maps are the workhorses; structs group related fields (no classes in
Go).

**Next:** test what you've learned.
