# Traits & generics

**Generics** write code over any type; **traits** are shared behaviour (like
interfaces) you can require.

```rust
trait Area {
    fn area(&self) -> f64;
}

struct Circle { r: f64 }
impl Area for Circle {
    fn area(&self) -> f64 { 3.14 * self.r * self.r }
}
```

## Generic functions with trait bounds

```rust
fn print_area<T: Area>(shape: &T) {     // T must implement Area
    println!("{}", shape.area());
}
```

Common derivable traits save boilerplate:

```rust
#[derive(Debug, Clone, PartialEq)]
struct Point { x: i32, y: i32 }
```

Traits + generics give Rust zero-cost abstraction: generic code compiles down
to the same machine code you'd write by hand.

**Next:** test what you've learned.
