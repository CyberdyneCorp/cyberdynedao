# Control flow & the DOM

```javascript
if (score >= 90) grade = "A";
else grade = "B";

for (const n of nums) console.log(n);   // for...of iterates values
while (x < 10) x++;
```

## Talking to the page

In the browser, the **DOM** is the live tree of elements. JavaScript reads and
changes it:

```javascript
const btn = document.querySelector("#go");
btn.textContent = "Click me";

btn.addEventListener("click", () => {
    alert("clicked!");
});
```

- `querySelector` finds an element by CSS selector.
- `addEventListener` runs a callback on events (`click`, `input`, `submit`…).

This event-driven model is the heart of interactive web pages.

**Next:** test what you've learned.
