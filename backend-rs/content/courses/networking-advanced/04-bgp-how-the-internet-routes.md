# BGP & how the Internet routes

Within one organisation, OSPF/Dijkstra find shortest paths. But the Internet is
~75,000 independent networks — **Autonomous Systems (AS)**, each run by an ISP,
cloud, or enterprise. Routing *between* them is the job of the **Border Gateway
Protocol (BGP)**.

BGP is a **path-vector** protocol: ASes advertise "I can reach this prefix, via
this AS-path." Routers pick routes by **policy** — not just shortest path, but
business relationships (prefer a customer's route over a peer's over a
provider's), because money and contracts, not just hops, decide how traffic
flows. BGP is what stitches the networks into *the* Internet.

Two things make BGP famous:

- **It runs the Internet** — every cross-network packet depends on BGP routes
  converging.
- **It's fragile and trust-based** — historically a network could announce
  prefixes it doesn't own (**route hijacking**) or leak routes, causing global
  outages (a single misconfiguration has taken big sites offline). **RPKI**
  (signed route origins) is the ongoing fix.

You won't configure BGP early in your career, but understanding it explains a
lot: why a fibre cut in one country slows traffic elsewhere, why routing changes
take minutes to propagate globally, and why "the Internet is down" is sometimes
really "BGP convergence is in progress."
