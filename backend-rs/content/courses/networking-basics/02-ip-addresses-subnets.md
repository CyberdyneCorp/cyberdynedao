# IP addresses & subnets

Every host on an IP network has an **IP address**. IPv4 is 32 bits, written as
four **octets**: `192.168.1.10`. An address splits into a **network part** and a
**host part**; a **subnet mask** (or **CIDR** prefix) says where the split is.

**CIDR notation** `192.168.1.0/24` means "the first 24 bits are the network".
So:

- **Network address** = host bits all 0 → `192.168.1.0`
- **Broadcast address** = host bits all 1 → `192.168.1.255`
- **Usable hosts** = $2^{(32 - \text{prefix})} - 2$ (minus network & broadcast)

A `/24` gives $2^8 - 2 = 254$ hosts; a `/30` (point-to-point link) gives just 2.

```plot
{"title": "Usable hosts shrink as the prefix grows", "xLabel": "CIDR prefix length", "yLabel": "usable hosts", "xRange": [24, 31], "yRange": [0, 260], "functions": [{"expr": "2^(32 - x) - 2", "label": "2^(32−prefix) − 2", "color": "#2563eb"}]}
```

**Private ranges** (RFC 1918) are reusable inside any network and not routed on
the public Internet: `10.0.0.0/8`, `172.16.0.0/12`, `192.168.0.0/16`. Your home
router hands these out and uses **NAT** (later) to share one public address.

**Subnetting** carves a big block into smaller ones by borrowing host bits for
the network part — how organisations split address space among departments. You
do the bit math by hand next.
