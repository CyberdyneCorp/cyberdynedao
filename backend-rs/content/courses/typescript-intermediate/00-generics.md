# Generics

Generics write reusable code that keeps its types instead of falling back to
`any`:

```typescript
function first<T>(arr: T[]): T | undefined {
    return arr[0];
}

first([1, 2, 3]);       // T = number  -> number | undefined
first(["a", "b"]);      // T = string  -> string | undefined
```

## Generic interfaces & constraints

```typescript
interface Box<T> { value: T; }
const b: Box<number> = { value: 42 };

function longest<T extends { length: number }>(a: T, b: T): T {
    return a.length >= b.length ? a : b;   // T must have .length
}
```

`extends` constrains what `T` can be, so you can safely use its members.
Generics are how typed collections, promises (`Promise<T>`), and APIs stay
type-safe.

**Next:** narrowing.
