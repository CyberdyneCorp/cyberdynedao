# The modern web: HTTP/2, HTTP/3 & QUIC

HTTP's *semantics* (methods, status codes) have barely changed — but how it moves
bytes has been overhauled for speed.

**HTTP/1.1** — one request at a time per connection. **Head-of-line blocking**:
a slow response stalls everything behind it. Browsers worked around it by opening
many parallel connections (wasteful).

**HTTP/2** — **multiplexing**: many requests/responses share one TCP connection
as interleaved **streams**, plus header compression (HPACK) and server push. Far
fewer connections, much faster page loads. But one problem remains: it still runs
on **TCP**, so a single lost packet stalls *all* streams (TCP-level
head-of-line blocking).

**HTTP/3 + QUIC** — the big leap: replace TCP with **QUIC**, a new transport
built **on UDP**. QUIC gives each stream **independent** delivery (a lost packet
only stalls *its* stream), folds the **TLS handshake into the connection setup**
(0–1 RTT — faster first byte), and survives network changes (Wi-Fi → cellular)
via **connection IDs** without reconnecting. It moves congestion control into
user space, so it can evolve without OS changes.

Also worth knowing: **WebSockets** (full-duplex persistent connections for
real-time apps) and **gRPC** (HTTP/2-based RPC with protobuf, common between
microservices). The throughline: the web keeps pushing latency down — multiplex
to avoid blocking, fold handshakes to cut round-trips, and get closer to the user
(CDNs). Everything you've learned — TCP, congestion, BDP, TLS — comes together
here.
