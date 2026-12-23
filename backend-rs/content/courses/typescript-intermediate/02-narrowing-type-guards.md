# Narrowing & type guards

When a value is a union, TypeScript **narrows** it to a specific type as you
check it — so member access is safe.

```typescript
function format(x: string | number): string {
    if (typeof x === "number") {
        return x.toFixed(2);   // here x is a number
    }
    return x.toUpperCase();    // here x is a string
}
```

Guards: `typeof` (primitives), `instanceof` (classes), `in` (property exists),
and truthiness checks.

## Discriminated unions

A shared literal tag lets TS narrow object unions exhaustively:

```typescript
type Shape =
    | { kind: "circle"; r: number }
    | { kind: "rect"; w: number; h: number };

function area(s: Shape): number {
    switch (s.kind) {
        case "circle": return Math.PI * s.r ** 2;
        case "rect":   return s.w * s.h;
    }
}
```

**Next:** utility types and classes.
