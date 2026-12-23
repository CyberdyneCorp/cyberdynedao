
# Ensembl, genome browsers and coordinates

**Ensembl** (EMBL-EBI) is an integrative genome resource: for each species it
ties a **genome assembly** to gene/transcript **annotation**, comparative
genomics (orthologues, gene trees), variation and regulation, all over a shared
coordinate system. The unit of location is `assembly:chromosome:start-end:strand`
(e.g. `GRCh38:11:5225464-5229395:-1`), and every analysis must declare which
**assembly** it uses — coordinates are meaningless without it.

```mermaid
flowchart LR
  ASM["Assembly (GRCh38)"] --> ANN["Gene / transcript annotation"]
  ANN --> COMP["Comparative: orthologues, trees"]
  ANN --> VAR["Variation"]
  ANN --> REG["Regulation"]
  ASM --> LIFT["Liftover between assemblies"]
```

Because assemblies are revised (GRCh37 → GRCh38), the **same biological locus
has different coordinates** across releases, and a coordinate without its
assembly is a common, silent source of error. Tools like **liftOver/CrossMap**
remap features between assemblies, but not every region maps cleanly.

Genome browsers (Ensembl, the UCSC Genome Browser, JBrowse) render these tracks
visually, but their real power for analysis is the **export and API** layer
behind them, and **BioMart**, which lets you pull custom tabular slices (e.g.
all human kinase transcripts with their UniProt IDs) without writing SQL.

**Next:** driving these resources programmatically through APIs.
