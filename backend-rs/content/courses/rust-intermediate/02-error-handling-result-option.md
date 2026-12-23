# Error handling: Result, Option & ?

Rust has no exceptions. Fallible operations return an enum you must handle.

```rust
enum Option<T> { Some(T), None }          // a value that may be absent
enum Result<T, E> { Ok(T), Err(E) }       // success or failure
```

```rust
fn find(v: &[i32], x: i32) -> Option<usize> {
    v.iter().position(|&n| n == x)
}

match find(&nums, 7) {
    Some(i) => println!("at {i}"),
    None => println!("missing"),
}
```

## The `?` operator

`?` propagates an error early — return it if `Err`, otherwise unwrap the `Ok`:

```rust
fn read_count(path: &str) -> Result<i32, std::io::Error> {
    let text = std::fs::read_to_string(path)?;   // returns Err on failure
    Ok(text.trim().parse().unwrap_or(0))
}
```

This keeps the happy path clean while forcing every error to be handled.

**Next:** generics and traits.
