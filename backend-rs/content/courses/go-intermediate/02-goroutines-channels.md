# Goroutines & channels

A **goroutine** is a function running concurrently — extremely cheap (thousands
are fine). Just prefix a call with `go`:

```go
go doWork()   // runs concurrently; main continues
```

## Channels

Goroutines communicate by passing values over **channels** (don't share memory
— share by communicating):

```go
ch := make(chan int)

go func() { ch <- 42 }()   // send
v := <-ch                  // receive (blocks until a value arrives)

// fan-in with select:
select {
case v := <-ch1: use(v)
case v := <-ch2: use(v)
}
```

Use `sync.WaitGroup` to wait for many goroutines, and buffered channels
(`make(chan int, 10)`) when you don't want sends to block.

**Next:** errors, defer, and modules.
