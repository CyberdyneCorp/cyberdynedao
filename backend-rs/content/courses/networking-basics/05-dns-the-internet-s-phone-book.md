# DNS: the Internet's phone book

Humans use names (`cyberdynecorp.ai`); routers need IP addresses. The **Domain
Name System (DNS)** translates between them — a massive, distributed, cached
directory.

A lookup walks a **hierarchy** of name servers:

1. Your **resolver** (often your ISP's or a public one like `1.1.1.1`) gets the
   query.
2. It asks a **root** server → which points to the **TLD** server (`.ai`).
3. The TLD points to the domain's **authoritative** server.
4. That returns the answer (e.g. an **A record**: name → IPv4).

Every step is **cached** with a **TTL** (time-to-live), so popular names resolve
instantly without hitting the root each time.

Common **record types**:

- **A / AAAA** — name → IPv4 / IPv6 address.
- **CNAME** — an alias (name → another name).
- **MX** — mail server for the domain.
- **TXT** — arbitrary text (SPF, domain verification).
- **NS** — the authoritative name servers.

DNS is foundational and a frequent culprit ("it's always DNS"): a wrong record
or stale cache breaks everything downstream. It's also security-sensitive —
hijacking it redirects users — which is why **DNSSEC** (signed records) and
encrypted DNS (DoH/DoT) exist.
