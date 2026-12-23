# Auth protocols: sessions, OAuth2 & JWT

**Sessions (stateful).** After login the server creates a session, stores it,
and hands the browser a random **session id** cookie. Every request sends the
cookie; the server looks it up. Simple, easy to revoke (delete the session).

**JWT (stateless).** A **JSON Web Token** is a signed token the client carries —
`header.payload.signature`. The server verifies the signature (HMAC or public
key) without a lookup, reading claims (user id, expiry, scopes) straight from
the payload. Scales horizontally, but **hard to revoke** before expiry, so keep
lifetimes short and pair with refresh tokens. The payload is only **Base64, not
encrypted** — never put secrets in it.

**OAuth2 / OpenID Connect.** *Delegated* authorization — "Log in with Google."
Your app never sees the user's Google password; instead Google issues a scoped
**access token** after the user consents. OIDC adds an **id token** (a JWT) for
authentication on top.

Pitfalls: store tokens safely (HttpOnly/SameSite cookies beat localStorage for
web), validate **every** token's signature, issuer, audience and expiry, and
always use **short-lived** access tokens with refresh.
