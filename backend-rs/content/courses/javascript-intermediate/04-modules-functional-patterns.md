# Modules & functional patterns

Split code across files with ES **modules**:

```javascript
// math.js
export function add(a, b) { return a + b; }
export const PI = 3.14159;

// app.js
import { add, PI } from "./math.js";
```

## Functional patterns

Transform data without mutating it:

```javascript
const nums = [1, 2, 3, 4];
const total = nums.reduce((sum, n) => sum + n, 0);   // 10
const doubled = nums.map((n) => n * 2);
const evens = nums.filter((n) => n % 2 === 0);
```

## Spread & destructuring

```javascript
const merged = { ...defaults, ...overrides };   // spread
const [first, ...rest] = nums;                   // rest
const { name, age = 0 } = user;                  // defaults
```

These immutable, declarative patterns dominate modern JS (and React).

**Next:** test what you've learned.
