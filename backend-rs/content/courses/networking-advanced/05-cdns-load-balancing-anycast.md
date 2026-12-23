# CDNs, load balancing & anycast

Physics caps latency — data can't beat the speed of light, so a server in
Frankfurt always feels slow from Sydney. The fix is to **move content closer to
users** and **spread load**.

- **CDN (Content Delivery Network)** — cache static content (images, video, JS,
  even API responses) on **edge servers** in hundreds of cities. A user fetches
  from the nearest edge → much lower latency, less origin load, and resilience
  against traffic spikes/DDoS. (This is squarely Cyberdyne's serving domain.)
- **Load balancing** — spread requests across many backend servers so no one is
  overwhelmed. Strategies: round-robin, least-connections, latency-based,
  consistent hashing. Layer 4 (by IP/port) vs Layer 7 (by HTTP path/host) load
  balancers. Adds horizontal scalability **and** redundancy.
- **Anycast** — advertise the *same* IP address from many locations; BGP routes
  each user to the **topologically nearest** instance. It's how DNS resolvers
  (`1.1.1.1`) and CDNs send you to a close edge with a single address, and a key
  DDoS defence (attack traffic is dispersed across sites).

Together these turn a single origin into a globally fast, resilient service. The
guiding principle echoes the BDP lesson: **reduce latency by reducing distance**,
and **survive load by spreading it**.
