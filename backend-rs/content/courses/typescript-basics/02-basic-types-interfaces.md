# Basic types & interfaces

```typescript
let id: number = 1;
let tags: string[] = ["a", "b"];      // array
let pair: [string, number] = ["x", 1]; // tuple
let data: any;                         // opt out of checking (avoid)
let value: unknown;                    // safe "any" — must narrow first
```

## Interfaces describe object shapes

```typescript
interface User {
    name: string;
    age: number;
    email?: string;        // optional
    readonly id: number;   // can't be reassigned
}

const u: User = { name: "Ada", age: 36, id: 1 };
```

If an object has the required properties, it fits the interface (structural
typing). `type` aliases do much the same: `type ID = string | number;`.

**Next:** typed functions and union types.
