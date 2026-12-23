# Authentication & sessions

HTTP is **stateless**, so the server can't inherently tell that two requests come
from the same logged-in user. **Authentication** answers *who are you?* and
**authorization** answers *what may you do?* — and the app must carry that identity
across stateless requests.

First, **never store passwords in plaintext.** Hash them with a slow, salted
algorithm (**bcrypt/argon2**) so a database leak doesn't expose them (Security
track).

Two dominant ways to carry identity after login:

- **Session cookies (stateful).** On login the server creates a **session**,
  stores it (in memory/Redis/DB), and sends a **cookie** with the session ID. The
  browser auto-attaches the cookie to every request; the server looks it up.
  Easy to **revoke** (delete the session), but the server must **store** sessions
  (state to scale).
- **Tokens / JWT (stateless).** On login the server returns a **signed token**
  (**JWT**) containing claims (user id, roles, expiry). The client sends it in the
  `Authorization: Bearer ...` header; the server **verifies the signature** —
  **no server-side lookup**, so it scales and works across services. Downsides:
  **hard to revoke** before expiry, and you must store it safely on the client.

**Cookie security flags** matter enormously: `HttpOnly` (JS can't read it → blunts
XSS theft), `Secure` (HTTPS only), `SameSite` (limits cross-site sending → blunts
CSRF).

**OAuth 2.0 / OpenID Connect** handle "**log in with Google/GitHub**": your app
redirects to the provider, the user approves, and you receive a token proving
identity — so you never handle their password. Common for third-party login and
delegated API access.

The non-negotiable principle: **enforce auth on the server, every time.** Hiding
an admin button in the frontend is UX, not security — the client is untrusted, so
every protected endpoint must independently check identity and permissions. You'll
practise the server's first duty — **validating untrusted input** — next.
