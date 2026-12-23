# Getting started with Go

Go is small, compiled, and fast to build — designed for readable backend and
cloud software. There's essentially one way to write things, and `gofmt`
formats it for you.

```go
package main

import "fmt"

func main() {
    fmt.Println("Hello, Cyberdyne!")
}
```

```bash
go run main.go      # compile + run
go build            # produce a binary
```

- Every file belongs to a `package`; `main` is the entry point.
- `:=` declares and infers: `name := "Ada"`.
- Unused imports/variables are **compile errors** — Go keeps things tidy.

**Next:** types, variables, and Go's multiple-return functions.
