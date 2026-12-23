# What is a network?

A **network** is just devices (**hosts**) connected by **links** so they can
exchange data, joined by **switches** and **routers**. The **Internet** is a
network of networks — billions of hosts reachable through a chain of routers.

## Packet switching

The old telephone network used **circuit switching**: reserve a dedicated path
end-to-end for the whole call. Wasteful — the line sits idle between words.

The Internet uses **packet switching**: data is chopped into small **packets**,
each stamped with a destination address, and each is forwarded independently,
hop by hop, sharing links with everyone else's packets. Benefits:

- **Efficiency** — links are shared statistically; no idle reservations.
- **Resilience** — if a link dies, packets reroute around it.
- **Scale** — no per-conversation state in the core.

The cost is that packets can arrive **out of order, be delayed, or be lost** —
so higher layers must cope (that's what TCP does, next course).

Two numbers describe any link:

- **Bandwidth** — capacity, bits per second (how *wide* the pipe).
- **Latency** — delay for one bit to travel end-to-end (how *long* the pipe).

They're independent: a satellite link can have huge bandwidth but terrible
latency. Keeping packet-switching and these two metrics in mind makes the rest
of networking click.
