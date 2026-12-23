
# Aggregation, grouping and set operations

Beyond fetching rows, SQL **summarises** them. Aggregate functions —
`COUNT`, `SUM`, `AVG`, `MIN`, `MAX` — collapse many rows into one statistic.
`GROUP BY` partitions rows first, computing one aggregate per group, and
`HAVING` filters those groups (unlike `WHERE`, which filters rows before
grouping):

```sql
SELECT organism, COUNT(*) AS n_proteins, AVG(length) AS mean_len
FROM protein
GROUP BY organism
HAVING COUNT(*) > 1000
ORDER BY n_proteins DESC;
```

This single query answers "which organisms have over 1000 proteins, and how
long are they on average?" — the kind of cross-cutting question flat files
cannot answer cheaply.

```mermaid
flowchart LR
  ROWS["rows"] --> W["WHERE: filter rows"]
  W --> GB["GROUP BY: partition"]
  GB --> AGG["aggregate per group"]
  AGG --> H["HAVING: filter groups"]
  H --> ORD["ORDER BY / LIMIT"]
```

**Set operations** combine query results: `UNION` (distinct rows from either),
`INTERSECT` (in both — e.g. genes hit by two screens), and `EXCEPT` (in one but
not the other). Together with **subqueries** and **common table expressions
(CTEs)** they let you compose complex analytical questions from simple parts,
keeping queries readable as they grow.

**Next:** making those queries fast with indexes.
