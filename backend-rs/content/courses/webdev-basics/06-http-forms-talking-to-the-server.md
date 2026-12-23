# HTTP, forms & talking to the server

Everything the browser and server exchange rides on **HTTP** (Networking track,
now from the app side). A request has a **method**, a **path**, **headers**, and
sometimes a **body**; a response has a **status code**, **headers**, and a
**body**.

**Methods** map to intent (the basis of REST, next course):

- **GET** — read; no side effects; parameters go in the **query string**.
- **POST** — create/submit; data goes in the **body**.
- **PUT/PATCH** — update. **DELETE** — remove.

**Status codes** tell you what happened: **2xx** success, **3xx** redirect, **4xx**
your fault (400 bad request, 401 unauthorised, 404 not found), **5xx** server's
fault.

**HTML forms** are the classic way users send data:

```html
<form action="/signup" method="post">
  <label>Email <input type="email" name="email" required /></label>
  <button type="submit">Sign up</button>
</form>
```

On submit, the browser bundles the fields and sends them to `action` using
`method`. The **`name`** attributes become the keys the server reads.

Modern apps often skip the full-page submit and call the server from JavaScript
with **`fetch`**, sending/receiving **JSON** — the lingua franca of web APIs:

```js
const res = await fetch("/api/signup", {
  method: "POST",
  headers: { "Content-Type": "application/json" },
  body: JSON.stringify({ email })
});
const data = await res.json();
```

Because HTTP is **stateless**, the server can't tell two requests come from the
same user on its own — it uses **cookies** (a token echoed on every request) or
an **Authorization** header to maintain a **session** (auth is covered in the
Intermediate course). Two takeaways: **pick the method that matches intent**, and
**never trust input** — anything from the client (form fields, query strings,
JSON) can be forged, so the server must always **validate** it (you'll see how
soon).
