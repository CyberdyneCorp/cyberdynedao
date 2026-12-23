# APIs, message queues and designing a system end to end

Services talk to each other and to clients through **APIs** and, when work
should happen asynchronously, through **message queues**.

- **Synchronous API (REST / gRPC)** - the client calls and waits for a response. Simple, direct, good for reads and quick actions.
- **Asynchronous messaging (queues)** - the producer drops a message on a queue (for example Kafka, RabbitMQ, SQS) and a consumer processes it later. Decouples services, absorbs spikes, and smooths load.

Use a queue when work is slow, spiky, or can be retried: sending emails,
encoding video, processing uploads.

**Putting it together - a worked example: a URL shortener.**

```text
POST /shorten {url}   -> return short code
GET  /{code}          -> 301 redirect to long url

Flow:
  client -> load balancer -> app servers (stateless)
  write:  app -> generate code -> store {code, url} in DB
  read:   app -> check cache -> DB on miss -> redirect
  scale:  cache hot codes; shard the DB by code; replicate for reads
```

```mermaid
graph LR
    C["Client"] --> LB["Load balancer"]
    LB --> APP["App servers"]
    APP --> CA["Cache"]
    APP --> DB["Database"]
    APP --> MQ["Message queue"]
    MQ --> WK["Workers"]
```

Interview tip: end every design by walking the read path and the write path,
then say where you would add a cache, a queue, replication, and sharding.
