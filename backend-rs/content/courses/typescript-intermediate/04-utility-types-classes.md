# Utility types & classes

TypeScript ships **utility types** that transform existing types — no need to
re-declare:

```typescript
interface User { id: number; name: string; email: string; }

type Draft = Partial<User>;          // all properties optional
type Public = Omit<User, "email">;   // drop email
type NameOnly = Pick<User, "name">;  // keep only name
type ById = Record<number, User>;    // { [id: number]: User }
```

## Classes & enums

```typescript
class Account {
    private balance = 0;             // access modifier
    constructor(readonly owner: string) {}
    deposit(n: number) { this.balance += n; }
}

enum Status { Active, Disabled }     // named constants
let s: Status = Status.Active;
```

`private`/`protected`/`public` and `readonly` are checked at compile time.
Together, utility types + generics let you describe almost any shape precisely.

**Next:** test what you've learned.
