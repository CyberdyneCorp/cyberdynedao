# Closures, this & prototypes

A **closure** is a function that remembers the variables from where it was
created — the basis of private state and callbacks:

```javascript
function counter() {
    let n = 0;
    return () => ++n;        // closes over n
}
const next = counter();
next(); next();   // 1, 2
```

## `this`

`this` depends on **how a function is called**. Arrow functions don't have
their own `this` — they inherit it, which is usually what you want in
callbacks:

```javascript
const obj = {
    items: [1, 2],
    show() { this.items.forEach((i) => console.log(this.items)); } // arrow keeps `this`
};
```

## Prototypes

Objects inherit from other objects via the **prototype chain**; `class` is
modern sugar over it:

```javascript
class Animal {
    constructor(name) { this.name = name; }
    speak() { return `${this.name} makes a sound`; }
}
```

**Next:** modules and functional patterns.
