# Getting started with Rust

Rust is a systems language focused on **safety** and **performance** — no
garbage collector, no data races, errors caught at compile time. `cargo` is its
build tool and package manager.

```bash
cargo new hello && cd hello
cargo run
```

```rust
fn main() {
    let name = "Cyberdyne";       // immutable by default
    let mut count = 0;            // `mut` to allow change
    count += 1;
    println!("Hello, {name}! ({count})");   // println! is a macro
}
```

- Variables are **immutable by default** — add `mut` to change them.
- **Shadowing** lets you reuse a name: `let x = 5; let x = x + 1;`.
- `!` marks a macro (`println!`, `vec!`).

**Next:** types and control flow.
