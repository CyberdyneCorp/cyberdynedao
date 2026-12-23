# The web security model

The browser runs untrusted code from everywhere, so it enforces a strict security
model — and your app must cooperate. The essentials every web dev must know
(Security track goes deeper):

- **XSS (Cross-Site Scripting)** — an attacker gets **their** JavaScript to run in
  **your** page (e.g. a comment containing `<script>`), stealing cookies or acting
  as the user. **Defence:** **escape/encode** all user data on output (Basics
  lab), prefer framework auto-escaping, and set a **Content-Security-Policy**.
- **CSRF (Cross-Site Request Forgery)** — a malicious site tricks the user's
  browser into making a **state-changing request** to your app using their
  logged-in cookies. **Defence:** **`SameSite` cookies**, **CSRF tokens**, and
  requiring a custom header for sensitive actions.
- **The Same-Origin Policy (SOP)** — the browser's bedrock rule: a page can't read
  responses from a **different origin** (scheme + host + port) unless allowed.
  This is why one site's JS can't read another's data.
- **CORS (Cross-Origin Resource Sharing)** — the controlled **exception** to SOP:
  a server opts in with `Access-Control-Allow-Origin` headers so a browser app on
  `app.example.com` may call `api.example.com`. CORS is enforced **by the
  browser**, configured **by the server** — and frequently misunderstood (it's not
  a server-side firewall).
- **CSP (Content-Security-Policy)** — a header that whitelists where scripts/styles
  may load from, sharply reducing XSS impact even if a hole exists.
- **HTTPS everywhere** — TLS encrypts and authenticates traffic; serve it on every
  route (`Strict-Transport-Security` to enforce it). No exceptions for login pages.

The unifying principles: **never trust client input** (validate + escape),
**defence in depth** (multiple layers, so one failure isn't fatal), and **least
privilege** (cookies `HttpOnly`/`Secure`/`SameSite`, minimal CORS, tight CSP).
Most breaches exploit a handful of these basics — knowing them is the difference
between an app that's merely working and one that's safe to ship. You'll implement
the core XSS defence next.
