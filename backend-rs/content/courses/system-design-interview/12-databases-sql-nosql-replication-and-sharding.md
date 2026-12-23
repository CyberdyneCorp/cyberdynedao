# Databases: SQL, NoSQL, replication and sharding

The data store is usually the hardest part to scale. Two broad families:

- **SQL (relational)** - tables with a fixed schema, strong consistency, and joins. Great when data is structured and you need transactions (ACID). Examples: PostgreSQL, MySQL.
- **NoSQL** - flexible schema, built to scale horizontally. Types include key-value, document, wide-column, and graph. Great for huge scale and simple access patterns. Examples: DynamoDB, MongoDB, Cassandra.

Two techniques scale a database:

- **Replication** - copy data to multiple nodes. A **primary** takes writes; **replicas** serve reads. Improves read throughput and availability.
- **Sharding (partitioning)** - split the data across nodes by a **shard key** (for example user id) so each node holds a slice. Improves write throughput and storage, but cross-shard queries get harder.

```text
Replication:  writes -> primary -> replicated to replica1, replica2 (reads)
Sharding:     users A-M -> shard 1 ; users N-Z -> shard 2
  Pick a shard key with even distribution to avoid a "hot" shard.
```

```mermaid
graph TD
    W["Writes"] --> P["Primary"]
    P --> R1["Replica 1 reads"]
    P --> R2["Replica 2 reads"]
    APP["App"] --> SK{"Shard key"}
    SK --> S1["Shard 1"]
    SK --> S2["Shard 2"]
```

Interview tip: choose SQL vs NoSQL from the access pattern and consistency
needs, then scale reads with replication and writes with sharding.
