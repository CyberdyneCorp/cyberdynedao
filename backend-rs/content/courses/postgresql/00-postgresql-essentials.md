# PostgreSQL essentials

**PostgreSQL** ("Postgres") is a powerful, standards-compliant, fully
**ACID** open-source database. It speaks standard SQL and adds a lot on top.

Connect and explore with the `psql` shell:

```bash
psql postgres://user:pass@localhost:5432/mydb
```

```text
\l            list databases
\dt           list tables
\d users      describe a table
\q            quit
```

## Rich types

Beyond the usual `INTEGER`/`TEXT`, Postgres has first-class `BOOLEAN`,
`TIMESTAMPTZ`, `UUID`, `NUMERIC`, **arrays**, `JSONB`, and even custom types:

```sql
CREATE TABLE events (
    id      BIGSERIAL PRIMARY KEY,   -- auto-incrementing
    tags    TEXT[],                  -- an array column
    payload JSONB,                   -- binary JSON (next lesson)
    at      TIMESTAMPTZ DEFAULT now()
);
```

It's also **extensible** — extensions like `pgvector` (embeddings) and PostGIS
(geospatial) add whole new capabilities.

**Next:** the features that set Postgres apart.
