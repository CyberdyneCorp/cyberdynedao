# Securing data in transit: TLS

When your browser shows the padlock, **TLS** (Transport Layer Security, the "S"
in HTTPS) is doing three jobs at once:

1. **Confidentiality** — the connection is encrypted, so eavesdroppers see
   gibberish.
2. **Integrity** — tampering in flight is detected.
3. **Authentication** — you're really talking to the site you think you are.

That third job relies on **certificates**. A site presents a certificate signed
by a **Certificate Authority (CA)** your device trusts. The cert binds the
domain name to a **public key**; your browser verifies the signature chain up to
a trusted root. If it doesn't check out (expired, wrong domain, untrusted
issuer), you get the scary warning.

The handshake then uses **asymmetric crypto** to agree on a fresh **symmetric**
session key (fast for bulk data) — you'll see the why in the next course.

Practical takeaways: serve **everything** over HTTPS, redirect HTTP→HTTPS, use
**HSTS**, keep certificates auto-renewed (Let's Encrypt), and never ship an app
that ignores certificate errors.
