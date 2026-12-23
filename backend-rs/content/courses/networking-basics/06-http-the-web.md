# HTTP & the web

**HTTP** (HyperText Transfer Protocol) is the application-layer protocol of the
web — a simple **request/response** conversation over TCP.

A request:

```
GET /courses HTTP/1.1
Host: cyberdynecorp.ai
Accept: application/json
```

A response:

```
HTTP/1.1 200 OK
Content-Type: application/json

{ "courses": [ ... ] }
```

**Methods** (the verb):

- **GET** — read a resource (no side effects).
- **POST** — create / submit.
- **PUT/PATCH** — update. **DELETE** — remove.

**Status codes** (the result class):

- **2xx** success (200 OK, 201 Created)
- **3xx** redirect (301 moved, 304 not modified)
- **4xx** client error (400 bad request, 401 unauthorized, 404 not found)
- **5xx** server error (500, 503)

HTTP is **stateless** — each request stands alone — so apps track sessions with
**cookies** or tokens. **HTTPS** is HTTP over **TLS**: the same protocol,
encrypted and authenticated (your Security course covers the handshake).

This request/response model underpins REST APIs, the courses you're reading now,
and almost every app you use. Newer versions (HTTP/2, HTTP/3) keep these
semantics but change *how* bytes move on the wire — covered in the Advanced
course.
