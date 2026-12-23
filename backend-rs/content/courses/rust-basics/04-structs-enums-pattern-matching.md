# Structs, enums & pattern matching

```rust
struct Point { x: i32, y: i32 }
let p = Point { x: 1, y: 2 };

impl Point {                      // methods go in an impl block
    fn dist(&self) -> f64 {
        ((self.x.pow(2) + self.y.pow(2)) as f64).sqrt()
    }
}
```

## Enums carry data

Rust enums are powerful — each variant can hold different data:

```rust
enum Shape {
    Circle(f64),            // radius
    Rect { w: f64, h: f64 },
}

let s = Shape::Circle(2.0);
let area = match s {
    Shape::Circle(r) => 3.14 * r * r,
    Shape::Rect { w, h } => w * h,
};
```

`Option<T>` and `Result<T, E>` (next course) are just enums — which is why
`match` is everywhere in Rust.

**Next:** test what you've learned.
