# Performance & integrity

## Indexes

Postgres offers several index types for different jobs:

```sql
CREATE INDEX idx_users_email ON users(email);          -- B-tree (default)
CREATE INDEX idx_events_payload ON events USING GIN (payload);  -- JSONB/arrays
```

B-tree suits equality/range lookups; **GIN** indexes power fast JSONB and array
containment queries.

## EXPLAIN — see the plan

```sql
EXPLAIN ANALYZE SELECT * FROM users WHERE email = 'a@b.com';
```

`EXPLAIN ANALYZE` shows how Postgres executes a query and where the time goes —
a "Seq Scan" on a big table usually means you need an index.

## Integrity

Let the database enforce correctness:

```sql
ALTER TABLE orders
  ADD CONSTRAINT fk_user FOREIGN KEY (user_id) REFERENCES users(id);
```

Foreign keys, `CHECK`, `UNIQUE`, and `NOT NULL` constraints — wrapped in
transactions (`BEGIN`/`COMMIT`) — keep your data consistent no matter what the
application does.

**Next:** test what you've learned.
