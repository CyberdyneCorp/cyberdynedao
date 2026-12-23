# Building & consuming REST APIs

The frontend gets its data from the backend over an **API**. The dominant style
is **REST** — model your domain as **resources** addressed by URLs, manipulated
with HTTP methods.

**Resource-oriented design:**

```
GET    /courses          → list courses
POST   /courses          → create a course
GET    /courses/42       → fetch course 42
PUT    /courses/42       → replace course 42
PATCH  /courses/42       → update fields of course 42
DELETE /courses/42       → delete course 42
GET    /courses/42/lessons → sub-resource
```

Good REST conventions (they make an API predictable):

- **Nouns, not verbs** in paths (`/courses`, not `/getCourses`); the **method** is
  the verb.
- **Correct status codes** — 200 OK, 201 Created, 204 No Content, 400, 401, 403,
  404, 409 (conflict), 422 (validation), 500.
- **JSON** request/response bodies; consistent field naming.
- **Statelessness** — each request carries everything needed (auth token,
  params); the server keeps no per-client session in memory (scales horizontally).
- **Versioning** (`/api/v1/...`) so you can evolve without breaking clients.
- **Pagination, filtering, sorting** via query params for list endpoints.

**Consuming** an API from the frontend uses `fetch` and handles the **async,
fallible** nature of the network:

```js
async function getCourse(id) {
  const res = await fetch(`/api/v1/courses/${id}`);
  if (!res.ok) throw new Error(`HTTP ${res.status}`);   // check status!
  return res.json();
}
```

Always handle **loading**, **error**, and **empty** states — the request *will*
sometimes be slow or fail. Beyond REST you'll meet **GraphQL** (clients request
exactly the fields they need — Advanced course) and **gRPC** (binary RPC between
services). REST remains the default for public/web APIs because it's simple,
cacheable, and rides plain HTTP. You'll implement the heart of an API — a
**router** that maps method + path to a handler — next.
