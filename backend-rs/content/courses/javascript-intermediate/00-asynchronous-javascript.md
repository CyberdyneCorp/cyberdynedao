# Asynchronous JavaScript

JavaScript is single-threaded, so slow work (network, timers) runs
**asynchronously** — you get the result later via a **Promise**.

```javascript
// Old style: callbacks (can nest into "callback hell")
setTimeout(() => console.log("later"), 1000);

// Promises:
fetch("/api/user")
    .then((res) => res.json())
    .then((user) => console.log(user))
    .catch((err) => console.error(err));
```

## async / await

Syntactic sugar that makes async code read like sync code:

```javascript
async function loadUser() {
    try {
        const res = await fetch("/api/user");
        const user = await res.json();
        return user;
    } catch (err) {
        console.error(err);
    }
}
```

`await` pauses until the Promise resolves; run things in parallel with
`Promise.all([a, b])`.

**Next:** closures and `this`.
