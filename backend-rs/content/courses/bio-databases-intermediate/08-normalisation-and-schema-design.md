
# Normalisation and schema design

**Normalisation** is the discipline of structuring tables to eliminate
redundancy and the **update anomalies** it causes. If an organism's taxonomy is
copied into every protein row, fixing a renamed species means editing millions
of rows — and any miss leaves inconsistent data. The normal forms remove this:
**1NF** demands atomic values (no comma-lists of cross-references in a cell),
**2NF** removes partial dependencies on part of a composite key, and **3NF**
removes transitive dependencies (taxonomy belongs in an `organism` table the
protein merely references).

```mermaid
flowchart LR
  FLAT["Wide flat table (redundant)"] --> NF1["1NF: atomic cells"]
  NF1 --> NF2["2NF: no partial deps"]
  NF2 --> NF3["3NF: no transitive deps"]
  NF3 --> REF["Reference tables + FKs"]
```

Normalisation trades write-side cleanliness for read-side joins. In
analytical/warehouse settings — and in genome browsers serving heavy read
traffic — engineers often **denormalise** deliberately, precomputing joined
"wide" tables or materialised views to cut query latency, accepting controlled
redundancy. The right point on this spectrum depends on the read/write mix.

A sound schema also enforces **integrity constraints**: `NOT NULL`, `UNIQUE`,
foreign-key constraints and `CHECK` rules so the database itself rejects
impossible data (a negative sequence length, an orphaned transcript). Letting
the engine guard invariants beats trusting every client to behave.

**Next:** structure data and the ontologies that give records meaning.
