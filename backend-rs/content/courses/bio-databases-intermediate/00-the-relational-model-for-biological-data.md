
# The relational model for biological data

A **relational database** stores data as **tables** (relations) of rows
(tuples) and typed columns (attributes). Each table has a **primary key** that
uniquely identifies a row, and **foreign keys** that reference keys in other
tables, encoding relationships. For biological data this maps naturally: a
`gene` table, a `transcript` table referencing its gene, a `protein` table
referencing its transcript — the central dogma rendered as keys.

```mermaid
flowchart LR
  GENE["gene (gene_id PK)"] -->|gene_id FK| TX["transcript (tx_id PK, gene_id FK)"]
  TX -->|tx_id FK| PROT["protein (prot_id PK, tx_id FK)"]
  PROT -->|prot_id FK| XREF["xref (prot_id FK, db, accession)"]
```

We design schemas with **entity-relationship (ER) modelling**: identify
entities (gene, transcript, protein), their attributes, and the cardinality of
relationships — one gene has *many* transcripts (1:N), a protein may map to
*many* external databases (N:M, resolved by a junction table). Capturing these
cardinalities correctly prevents both data loss and duplication.

The payoff over flat files is **declarative querying**: you state *what* you
want, not how to fetch it, and the engine plans the execution. The relational
model, formalised by Codd in 1970, underlies the genome-browser back ends, LIMS
and warehouses you will query for the rest of this course.

**Next:** writing SQL to ask questions of the data.
