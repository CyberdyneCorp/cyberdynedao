
# Querying with SQL: SELECT and JOIN

**SQL** (Structured Query Language) is how we interrogate relational data. The
workhorse is `SELECT … FROM … WHERE`, choosing columns, a source table and a
row filter. To combine related tables you **JOIN** on matching keys:

```sql
SELECT g.symbol, t.tx_id, p.accession
FROM gene g
JOIN transcript t ON t.gene_id = g.gene_id
JOIN protein   p ON p.tx_id    = t.tx_id
WHERE g.organism = 'Homo sapiens';
```

An **INNER JOIN** keeps only rows with matches on both sides; a **LEFT JOIN**
keeps every left-hand row even when no match exists (yielding `NULL`s) — vital
when, say, listing all genes including those with no annotated protein. Getting
join type and condition right is the most common source of subtle errors in
biological queries.

```mermaid
flowchart LR
  G["gene"] -->|INNER JOIN on gene_id| T["transcript"]
  T -->|LEFT JOIN on tx_id| P["protein (may be NULL)"]
```

Filter predicates in `WHERE`, pattern-match with `LIKE`, restrict to sets with
`IN`, and bound numeric ranges (e.g. `WHERE length BETWEEN 100 AND 500`). A
well-formed `WHERE` clause is also what lets an **index** prune the search,
turning a full-table scan into a targeted lookup — the topic two lessons ahead.

**Next:** summarising data with aggregation and grouping.
