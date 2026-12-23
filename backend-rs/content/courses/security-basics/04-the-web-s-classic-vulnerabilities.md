# The web's classic vulnerabilities

Almost all of them share one root cause: **untrusted input treated as trusted
code or commands.**

- **Injection (SQL, command, LDAP)** — user input is concatenated into a query
  or shell command and changes its meaning. `'; DROP TABLE users;--` is the
  cliché. Fix: **parameterised queries** — data never becomes code.
- **Cross-Site Scripting (XSS)** — attacker input is rendered as HTML/JS in
  another user's browser, stealing sessions or defacing pages. Fix: **escape
  output** by context; use a strict Content-Security-Policy.
- **Cross-Site Request Forgery (CSRF)** — a malicious site makes the victim's
  browser send an authenticated request to yours. Fix: **anti-CSRF tokens**,
  SameSite cookies.
- **Broken authentication / session management** — weak passwords, leaked
  tokens, sessions that never expire.
- **Insecure direct object references** — `/invoice?id=124` lets you read
  `id=125`. Fix: **authorize every access**, don't trust the id.

The unifying defenses: **validate input, escape output, parameterise queries,
authorize every action, and never trust the client.** You'll simulate an
injection in the Intermediate course.
