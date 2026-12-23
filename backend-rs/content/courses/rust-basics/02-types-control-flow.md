# Types & control flow

```rust
let n: i32 = 42;        // integers: i32, u64, usize, ...
let pi = 3.14_f64;
let ok: bool = true;
let pair: (i32, &str) = (1, "a");   // tuple
let arr = [1, 2, 3];                // fixed array
```

Rust is **expression-based** — `if` and `match` return values:

```rust
let grade = if score >= 90 { "A" } else { "B" };

loop { break; }         // infinite loop
while x < 10 { x += 1; }
for i in 0..5 { }        // 0..5 is a range (5 excluded)
```

## match — exhaustive pattern matching

```rust
match n {
    0 => println!("zero"),
    1..=9 => println!("single digit"),
    _ => println!("big"),       // _ is the catch-all; match must be exhaustive
}
```

**Next:** modelling data with structs and enums.
