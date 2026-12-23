# Functions & union types

```typescript
function add(a: number, b: number): number {
    return a + b;
}

const greet = (name: string, greeting = "Hi"): string =>
    `${greeting}, ${name}`;
```

## Union & literal types

A **union** allows several types; **literal types** restrict to exact values:

```typescript
let id: string | number;     // either
id = "abc"; id = 123;

type Direction = "up" | "down";   // only these two strings
function move(dir: Direction) { } // move("left") is an error
```

Functions can return unions too — and TypeScript forces callers to handle each
case (next course: narrowing). Optional and default parameters keep call sites
clean.

**Next:** test what you've learned.
