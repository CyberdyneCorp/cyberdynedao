# Functions, scope, arrays & objects

```javascript
function add(a, b) { return a + b; }
const square = (x) => x * x;          // arrow function

// `let`/`const` are block-scoped:
if (true) { let x = 1; }
// x is not visible here
```

## Arrays (like Python lists)

```javascript
const nums = [1, 2, 3];
nums.push(4);
const doubled = nums.map((n) => n * 2);     // [2,4,6,8]
const evens = nums.filter((n) => n % 2 === 0);
```

## Objects (like Python dicts)

```javascript
const user = { name: "Ada", role: "admin" };
user.role;            // "admin"
user.active = true;   // add a key
const { name } = user; // destructuring -> name = "Ada"
```

**Next:** control flow and the DOM.
