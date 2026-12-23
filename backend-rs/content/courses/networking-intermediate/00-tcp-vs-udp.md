# TCP vs UDP

The transport layer adds **ports** (so many apps share one IP) and offers two
very different services.

**TCP** — *reliable, ordered, connection-oriented.*

- Establishes a connection (handshake), numbers every byte, **retransmits**
  what's lost, **reorders** what arrives jumbled, and applies **flow** and
  **congestion control**.
- Cost: setup latency and overhead. Use it when **correctness matters**: web,
  email, file transfer, APIs, databases.

**UDP** — *unreliable, unordered, connectionless.*

- Just wraps your data with ports and a checksum and fires it off. No handshake,
  no retransmit, no ordering.
- Benefit: **minimal latency and overhead**. Use it when **speed beats
  perfection** or you build your own reliability: live video/voice, gaming, DNS
  queries, QUIC (which puts reliability *on top* of UDP).

```
TCP: "Did you get packet 5? No? Here it is again." (reliable, slower)
UDP: "Here's the data." ...gone. (fast, best-effort)
```

**Ports** identify the app: a server listens on a well-known port (HTTP 80,
HTTPS 443, DNS 53, SSH 22); the client uses a random high port. A connection is
uniquely identified by the **4-tuple** (source IP+port, dest IP+port), which is
how one server handles thousands of simultaneous clients. Choosing TCP vs UDP is
one of the first design decisions for any networked app.
