# JavaScript fundamentals

**JavaScript (JS)** adds **behaviour** — it's the programming language of the
browser (and, via Node.js, the server). The essentials:

```js
// Variables: prefer const; use let when you must reassign. Avoid var.
const name = "Ada";
let count = 0;
count = count + 1;

// Types: string, number, boolean, null, undefined, object, array
const user = { name: "Ada", admin: true };   // object
const nums = [1, 2, 3];                        // array

// Functions (arrow form is idiomatic)
const square = (x) => x * x;
function greet(who) { return "Hi " + who; }
```

Control flow is C-like (`if/else`, `for`, `while`), plus powerful **array
methods** you'll use constantly:

```js
const doubled = nums.map((n) => n * 2);          // [2,4,6]
const evens   = nums.filter((n) => n % 2 === 0); // [2]
const total   = nums.reduce((a, n) => a + n, 0); // 6
```

Two gotchas worth knowing early:

- **`===` not `==`.** Use **strict equality** (`===`) — `==` does surprising type
  coercion (`0 == ""` is true!).
- **Truthiness.** `0`, `""`, `null`, `undefined`, `NaN` are **falsy**; almost
  everything else is **truthy**.

**Asynchronous JS** is central, because the browser must never freeze waiting for
the network. Modern code uses **promises** with `async/await`:

```js
async function loadCourses() {
  const res = await fetch("/api/courses");   // returns a Promise
  const data = await res.json();
  return data;
}
```

`await` pauses *this function* until the promise resolves, without blocking the
page. This is how you call backends (next courses).

JS runs on a **single thread** with an **event loop**: synchronous code runs to
completion, and async callbacks (timers, network, clicks) are queued and run when
the stack is clear. Internalising **non-blocking, event-driven** execution is the
key to thinking in JavaScript — you'll run web logic in code shortly.
