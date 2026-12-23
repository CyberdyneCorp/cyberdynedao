# Errors, defer & modules

`error` is just an interface; return it as the last value and wrap for context:

```go
if err != nil {
    return fmt.Errorf("loading config: %w", err)   // %w wraps
}
```

## defer / panic / recover

`defer` schedules cleanup that runs when the function returns — perfect for
closing resources:

```go
f, err := os.Open(name)
if err != nil { return err }
defer f.Close()        // runs no matter how we return
```

`panic` is for truly unrecoverable bugs; `recover` (inside a deferred func) can
catch one. Prefer returned errors for anything expected.

## Modules

```bash
go mod init example.com/app   # start a module
go get github.com/some/dep    # add a dependency
```

`go.mod` pins your dependencies — reproducible builds.

**Next:** test what you've learned.
