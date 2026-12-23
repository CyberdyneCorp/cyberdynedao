# IPv6: why and how

IPv4's 32 bits give ~4.3 billion addresses — long since exhausted for a planet of
tens of billions of devices. **IPv6** uses **128 bits**: about
$3.4\times10^{38}$ addresses, enough to never worry again.

Format — eight groups of four hex digits, with shorthand:

```
2001:0db8:0000:0000:0000:ff00:0042:8329
2001:db8::ff00:42:8329        # "::" collapses one run of zero groups
```

What changes:

- **No NAT needed** — every device can have a globally unique address, restoring
  true end-to-end connectivity.
- **Simpler headers** — fixed-size, faster for routers to process.
- **Built-in autoconfiguration** (SLAAC) — a host can derive its own address
  from the network prefix.
- **Security & multicast** improvements baked in.

The catch is the **transition**: IPv4 and IPv6 aren't directly compatible, so
the Internet runs **dual-stack** (both at once) with translation/tunnelling
mechanisms during the long migration. Adoption is now past ~40% of traffic and
climbing.

The takeaway: the address-scarcity workarounds you just learned (NAT, private
ranges) are IPv4-era patches; IPv6 is the real fix — abundant addresses and a
cleaner design — gradually becoming the default.
