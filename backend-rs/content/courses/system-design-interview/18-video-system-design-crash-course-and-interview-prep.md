## Summary

This crash course walks through the system design concepts you need for a system design interview, where the goal is not to write code but to explain how you glue an entire system together. It opens with the high level architecture of a single computer, explaining how data is measured in bits and bytes and how it flows through layers of increasing speed: nonvolatile disk storage (HDD or SSD) holds the OS and files, volatile RAM holds data currently in use, the even faster L1, L2, and L3 caches sit closest to the CPU, and the CPU fetches, decodes, and executes machine code that a compiler produced from high level languages. It then sketches a production app: a CI/CD pipeline, load balancers and reverse proxies distributing traffic, external storage and services, plus logging, monitoring, alerting, and a staging-first debugging workflow.

The video defines what makes a good design, centering on scalability, maintainability, and efficiency while planning for failure. It frames system design around three activities: moving data, storing data, and transforming data. It introduces the CAP theorem (Brewer's theorem), which says a distributed system can only guarantee two of consistency, availability, and partition tolerance at once, so every decision is a tradeoff for a specific use case. It quantifies reliability through availability percentages (the golden five nines), SLOs and SLAs, fault tolerance, redundancy, and the speed metrics throughput (requests, queries, or bytes per unit time) and latency.

Networking basics follow: IPv4 versus IPv6 addressing, packets with IP headers, the reliable connection-oriented TCP versus the faster connectionless UDP, DNS translating domain names into IP addresses, ports, firewalls, and public versus private and static versus dynamic addresses. The course then surveys application layer protocols including HTTP with its status code series and methods, WebSockets for two-way real time updates, SMTP, IMAP, POP3, FTP, SSH, WebRTC, MQTT, AMQP, and RPC. API design covers CRUD over REST, GraphQL, and gRPC, plus idempotency, versioning for backward compatibility, rate limiting, and CORS.

To cut latency for distant users, the video explains caching at the browser, server, and database levels, cache hits and misses, cache control headers, write-around, write-through, and write-back strategies, and eviction policies like LRU and FIFO. Content delivery networks distribute static content geographically using pull-based or push-based approaches. Proxy servers are covered, distinguishing forward proxies (hiding the client) from reverse proxies (hiding the servers), and load balancing algorithms such as round robin, least connections, least response time, IP hashing, weighted variants, geographical, and consistent hashing, along with health checks and redundant failover.

Finally it dives into databases: relational SQL databases that are ACID compliant (atomicity, consistency, isolation, durability) versus schema-less NoSQL databases that relax consistency, plus in-memory stores like Redis. Scaling options are vertical (a bigger single machine, which has a hard limit) and horizontal (more machines via sharding or replication). It closes on performance techniques (caching, indexing, query optimization) and reminds you that the CAP theorem still governs which two properties to prioritize based on the interview requirements.

## Main ideas

- **Memory hierarchy**: Data moves from slow nonvolatile disk to volatile RAM to faster caches to the CPU, trading capacity for speed.
- **Three activities**: System design boils down to moving data, storing data, and transforming data.
- **CAP theorem**: A distributed system can guarantee only two of consistency, availability, and partition tolerance at once.
- **Availability**: Measured in nines, where 99.999 percent allows about 5 minutes of downtime per year and 99.9 percent allows about 8.76 hours.
- **Throughput vs latency**: Throughput is how much work per unit time; latency is how long one request takes, and optimizing one can hurt the other.
- **TCP vs UDP**: TCP is reliable and connection-oriented with a three-way handshake; UDP is faster and connectionless, good for video calls and streaming.
- **Caching and CDNs**: Caches at browser, server, and database levels plus geographically distributed CDNs reduce latency and server load.
- **Load balancing**: Algorithms like round robin, least connections, IP hashing, and consistent hashing spread traffic, backed by health checks and failover.
- **SQL vs NoSQL**: SQL databases are ACID compliant and structured; NoSQL databases are schema-less, flexible, and relax the consistency property.

## Mindmap

```mermaid
mindmap
  root((System Design Concepts))
    Computer Architecture
      Disk RAM cache CPU
      Compiler to machine code
    Scalability
      Vertical scaling up
      Horizontal scaling out
    Reliability
      Availability five nines
      Fault tolerance redundancy
    Networking
      IP TCP UDP DNS
      HTTP and WebSockets
    Caching and CDN
      Browser server database caches
      Content delivery networks
    Load Balancing
      Round robin
      Least connections hashing
    Databases
      SQL and NoSQL
      Sharding and replication
    CAP Theorem
      Consistency and availability
      Partition tolerance
```