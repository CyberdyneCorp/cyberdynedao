# The DOM & events

When the browser parses your HTML it builds the **DOM** (Document Object Model) —
a live **tree of objects**, one per element. JavaScript manipulates this tree to
change the page *after* it has loaded, which is what makes pages interactive.

**Selecting and changing elements:**

```js
const title = document.querySelector("h1");     // CSS-selector lookup
title.textContent = "Updated!";                  // change content
title.classList.add("highlight");                // change styling
const items = document.querySelectorAll(".item"); // a list
```

**Creating and inserting:**

```js
const li = document.createElement("li");
li.textContent = "New item";
document.querySelector("ul").appendChild(li);
```

**Events** are how you respond to the user — clicks, typing, submitting, scrolling.
You **add a listener**, a function that runs when the event fires:

```js
const button = document.querySelector("#buy");
button.addEventListener("click", (event) => {
  event.preventDefault();        // stop the default action (e.g. form submit)
  addToCart();
});
```

Two ideas make event handling scale:

- **The event object** carries details (which key, which element, mouse position)
  and methods like `preventDefault()` and `stopPropagation()`.
- **Event bubbling & delegation** — an event fires on the target then **bubbles
  up** through its ancestors. So instead of 100 listeners on 100 list items, you
  put **one** listener on the parent `<ul>` and check `event.target`. That's
  **event delegation** — fewer listeners, and it works for elements added later.

The big-picture pattern of all interactive UIs: **state changes → update the
DOM.** Naïve apps poke the DOM directly (as above); this gets unmanageable fast,
which is exactly the problem **frontend frameworks** (React, Svelte, Vue) solve by
letting you describe the UI as a function of state and updating the DOM for you —
the Intermediate course. First, you'll build core web logic by hand.
