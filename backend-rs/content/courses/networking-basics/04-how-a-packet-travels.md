# How a packet travels

You type a URL; how do bytes reach the server? Follow one packet.

1. **Name → address.** Your host asks **DNS** to turn `example.com` into an IP
   (next lesson).
2. **Local or remote?** Your host compares the destination IP to its own subnet
   (using the mask). **Same subnet** → deliver directly. **Different subnet** →
   send to the **default gateway** (your router).
3. **IP → MAC (ARP).** To put the packet on the local link, it needs the
   *next hop's* **MAC address** (the link-layer hardware address). **ARP**
   broadcasts "who has 192.168.1.1?" and caches the reply.
4. **Switching (within a LAN).** A **switch** forwards the frame to the right
   port using MAC addresses — it doesn't look at IP.
5. **Routing (between networks).** Each **router** looks at the **destination
   IP**, consults its **routing table**, and forwards toward the next hop —
   repeatedly, hop by hop, until the destination network is reached. The MAC
   addresses change every hop; the **IP addresses stay the same** end-to-end.

So two different address systems work together: **MAC** for "the next hop on
this link" and **IP** for "the ultimate destination across the Internet."
Switches operate on MAC (Layer 2, within a network); routers operate on IP
(Layer 3, between networks). `traceroute` shows you the actual chain of routers
a packet crosses to reach a host.
