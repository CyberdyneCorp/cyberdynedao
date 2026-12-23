# Why TypeScript

TypeScript is JavaScript plus **static types**. The compiler (`tsc`) catches
type mistakes before your code runs, then erases the types to produce plain JS.

```typescript
let name: string = "Ada";
let age: number = 36;
let ready: boolean = true;

function greet(person: string): string {
    return `Hi ${person}`;
}

greet(42);   // compile error: number is not a string
```

- Annotate with `: type`; often TS **infers** it, so you write less.
- All valid JavaScript is valid TypeScript — you adopt it gradually.

```bash
tsc app.ts        # type-check and compile to app.js
```

**Next:** the basic types and interfaces.
