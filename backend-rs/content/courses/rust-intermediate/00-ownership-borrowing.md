# Ownership & borrowing

Rust has no garbage collector and no manual `free` — memory is managed by
**ownership**, checked at compile time. Three rules:

1. each value has a single **owner**;
2. when the owner goes out of scope, the value is dropped (freed);
3. ownership can **move** to a new owner.

```rust
let s1 = String::from("hi");
let s2 = s1;          // ownership MOVES to s2
// println!("{s1}");  // ERROR: s1 no longer valid
```

## Borrowing

Instead of moving, you can **borrow** with references:

```rust
fn len(s: &String) -> usize { s.len() }   // & = shared borrow
let n = len(&s2);                          // s2 still usable

let mut t = String::from("hi");
t.push_str("!");                           // needs &mut to mutate
```

The rule: **many shared (`&`) borrows OR one mutable (`&mut`) borrow** — never
both. This is how Rust prevents data races at compile time.

**Next:** handling errors without exceptions.
