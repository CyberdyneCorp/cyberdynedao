
# Structure data, mmCIF and ontologies

Structural data has its own data model. The legacy **PDB format** packed atomic
coordinates into fixed-width columns, which broke for very large complexes.
Modern archives use **mmCIF/PDBx** (macromolecular Crystallographic Information
File), a self-describing key–value format organised into named categories
(`_atom_site`, `_entity`, `_struct_conn`) that maps cleanly onto relational
tables — each category is essentially a relation, each tag a column.

```mermaid
flowchart LR
  PDB["Legacy PDB (fixed columns)"] -->|superseded by| CIF["mmCIF / PDBx categories"]
  CIF --> AS["_atom_site (x,y,z,occupancy,B)"]
  CIF --> EN["_entity / _struct_conn"]
  AS --> REL["Loads into relational tables"]
```

Querying structures means asking content questions: which entries contain a
given ligand, fall below a resolution cutoff, or share a fold. Resolution
matters because lower (better) values mean more reliable coordinates.

Just as important is **controlled vocabulary**. The **Gene Ontology (GO)**
provides three structured, machine-readable hierarchies — molecular function,
biological process, cellular component — as a directed acyclic graph where a
term's annotations propagate to its ancestors. Ontologies turn free-text
guesses into queryable, comparable annotations, enabling enrichment analysis
and cross-database integration that plain keywords cannot support.

**Next:** check your relational and structural data skills.
