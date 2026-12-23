# NAT, DHCP & getting online

Two protocols quietly make every home and office network work.

**DHCP — automatic addressing.** When a device joins, it doesn't know its IP. It
broadcasts a **DHCP** request; the DHCP server (your router) **leases** it an
address plus the subnet mask, default gateway, and DNS servers. That's why you
plug in and "it just works" — no manual config.

**NAT — sharing one public address.** The world ran out of IPv4 addresses, so
your home gets **one** public IP while every device uses a **private** address
(`192.168.x.x`). **Network Address Translation** in your router rewrites
outgoing packets to use the public IP + a unique port, and remembers the mapping
so replies get back to the right device:

```
laptop 192.168.1.5:51000  →  [NAT]  →  203.0.113.7:40001  → server
                          ←  [NAT]  ←  (reply to :40001)   ←
```

Consequences worth knowing:

- **Many devices, one public IP** — NAT is why IPv4 survived as long as it has.
- **Inbound connections are hard** — outside hosts can't reach a device behind
  NAT unless you **port-forward**; this is why hosting a server at home needs
  configuration, and why P2P apps use **STUN/TURN** to "hole-punch".
- NAT is a side effect of address scarcity — **IPv6** (next lesson) has so many
  addresses it removes the need for it.
