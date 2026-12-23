# Getting started with JavaScript

JavaScript runs in every browser and (via Node.js) on servers. It's
dynamically typed — variables don't declare a type.

```javascript
const name = "Ada";     // can't be reassigned — prefer this
let age = 36;           // reassignable
// avoid `var` (old, function-scoped)

console.log(`${name} is ${age}`);   // template literal -> Ada is 36
```

## Types

```javascript
typeof "hi";     // "string"
typeof 42;       // "number"  (one number type for ints + floats)
typeof true;     // "boolean"
typeof undefined;// "undefined"
let nothing = null;
```

Beware loose equality: use `===` (strict), not `==` (coerces types).

**Next:** functions and scope.
