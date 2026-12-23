# The OWASP Top 10

The industry's consensus list of the most critical web risks. Know these by
name — interviewers and auditors expect it:

1. **Broken Access Control** — users act outside their permissions (the #1 risk).
   Enforce authz server-side, deny by default.
2. **Cryptographic Failures** — weak/missing encryption, secrets in transit or
   at rest. Use strong, current algorithms; protect keys.
3. **Injection** — SQL/NoSQL/command/LDAP. Parameterise; validate.
4. **Insecure Design** — flaws baked in before a line of code. Threat-model early.
5. **Security Misconfiguration** — default creds, verbose errors, open buckets.
6. **Vulnerable & Outdated Components** — that unpatched dependency. Scan and
   update (SCA tools).
7. **Identification & Authentication Failures** — weak passwords, broken
   sessions, no MFA.
8. **Software & Data Integrity Failures** — unsigned updates, insecure CI/CD,
   untrusted deserialization.
9. **Security Logging & Monitoring Failures** — you can't detect or investigate
   what you don't log.
10. **Server-Side Request Forgery (SSRF)** — the server is tricked into making
    requests to internal systems.

Notice how many are **design and configuration**, not exotic exploits — secure
defaults and reviews prevent most of them.
