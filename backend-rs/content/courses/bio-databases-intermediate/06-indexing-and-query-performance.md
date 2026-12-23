
# Indexing and query performance

Without help, the engine answers a `WHERE accession = 'P68871'` by reading
every row — a **full table scan**, cost $O(n)$ in the table size. An **index**,
typically a balanced **B-tree**, stores keys in sorted order so a lookup costs
$O(\log n)$: on a 10-million-row table that is the difference between millions
of reads and a couple of dozen. The contrast is dramatic as data grows:

```plot
{"title": "Lookup cost: full scan vs B-tree index", "xLabel": "rows (millions)", "yLabel": "reads (relative)", "xRange": [1, 10], "yRange": [0, 10], "grid": true, "functions": [{"expr": "x", "label": "full scan O(n)", "color": "#dc2626"}, {"expr": "log(x)+1", "label": "index O(log n)", "color": "#16a34a"}]}
```

Indexes are not free: each one costs storage and slows inserts/updates, since
the index must be maintained. So you index the columns that appear in `WHERE`,
`JOIN` and `ORDER BY` clauses — primary keys (indexed automatically), foreign
keys, and high-selectivity lookup columns like accessions.

```mermaid
flowchart LR
  Q["Query with WHERE/JOIN"] --> PLAN["Planner: EXPLAIN"]
  PLAN -->|index available| IDX["Index scan O(log n)"]
  PLAN -->|none / low selectivity| SCAN["Sequential scan O(n)"]
```

Use `EXPLAIN`/`EXPLAIN ANALYZE` to see the planner's chosen path and confirm an
index is actually used. Reading query plans — not guessing — is the core skill
of database performance tuning.

**Next:** organising the schema with normalisation.
