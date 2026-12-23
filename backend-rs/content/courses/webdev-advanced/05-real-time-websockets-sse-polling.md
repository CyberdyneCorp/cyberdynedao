# Real-time: WebSockets, SSE & polling

Plain HTTP is **client-pull**: the browser asks, the server answers. But chat,
live dashboards, notifications, collaborative editing, and games need the
**server to push** updates as they happen. The options, from simplest to most
capable:

- **Short polling** — the client repeatedly asks "anything new?" on a timer.
  Trivial to build, but wasteful (most responses are empty) and laggy (updates
  wait for the next poll). Fine for low-frequency, non-critical updates.
- **Long polling** — the client asks and the server **holds the request open**
  until it has data (or a timeout), then the client immediately re-asks. Near
  real-time over plain HTTP; a reasonable fallback.
- **Server-Sent Events (SSE)** — a **one-way** stream from server → client over a
  single long-lived HTTP connection (`EventSource`). Simple, auto-reconnects,
  perfect for **feeds/notifications/live scores** where only the server pushes.
- **WebSockets** — a **full-duplex, persistent** connection: after an HTTP
  **upgrade** handshake, both sides send messages anytime with low overhead. The
  right tool for **bidirectional, high-frequency** apps: chat, multiplayer games,
  collaborative editing, trading.

How to choose:

```
Only server → client, simple?      → SSE
Two-way, frequent, low latency?    → WebSockets
Occasional updates, must be simple? → long polling
```

Real-time adds operational weight: **persistent connections hold server
resources** (you can't keep millions cheaply — plan capacity and use a pub/sub
backend like Redis to fan out across servers), they need **reconnection/heartbeat**
logic, and they complicate **horizontal scaling** (a stateful connection is pinned
to one server, so you broadcast via a shared bus). Higher-level libraries
(Socket.IO, Phoenix Channels) and managed services (Pusher, Ably) handle much of
this. Start with the **simplest mechanism that meets the latency need** — often
SSE or even long polling — and reach for WebSockets when you truly need two-way,
high-frequency communication.
