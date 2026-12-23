# How the web works

Before writing a line of code, picture what happens when you open a page. You
type `cyberdynecorp.ai`; in under a second:

1. **DNS** turns the name into an IP address (Networking track).
2. Your browser opens a connection (TCP + **TLS** for HTTPS) and sends an
   **HTTP request**: `GET / HTTP/1.1`.
3. A **server** responds with an **HTTP response** — a status code and a body,
   usually an **HTML** document.
4. The browser **parses the HTML**, discovers it needs more files (CSS,
   JavaScript, images) and fetches each with more requests.
5. It builds the **DOM** (the page's tree), applies **CSS** to style it, runs
   **JavaScript** to make it interactive, and **paints** pixels to the screen.

Two roles, always:

- **Frontend (client-side)** — what runs in the browser: HTML, CSS, JavaScript.
  It's about presentation and interaction.
- **Backend (server-side)** — what runs on the server: application code and
  databases that produce the data and HTML. It's about logic, storage, and
  security.

They talk over **HTTP**, the request/response protocol that underpins everything
(methods like GET/POST, status codes like 200/404, headers, and a body). HTTP is
**stateless** — each request stands alone — so apps track who you are with
**cookies** or tokens.

The three frontend languages divide cleanly, and keeping them separate is the
foundation of maintainable web work:

- **HTML** — *structure & content* (the nouns).
- **CSS** — *presentation* (the looks).
- **JavaScript** — *behaviour* (the verbs).

You'll learn each in turn, then how the backend serves them.
