
# The three pillars: NCBI, UniProt, PDB

Three institutions anchor everyday bioinformatics. **NCBI** (National Center for
Biotechnology Information) hosts GenBank (nucleotide sequences), RefSeq
(curated reference sequences), PubMed (literature), Gene, and the BLAST search
service — all browsable through the **Entrez** cross-database system. **UniProt**
(a EMBL-EBI / SIB / PIR consortium) is the reference for protein sequence and
function, split into the manually reviewed **Swiss-Prot** and the automatically
annotated **TrEMBL**. The **Protein Data Bank** (PDB), run by the wwPDB, is the
single global archive of experimentally determined 3D macromolecular structures
from X-ray crystallography, cryo-EM and NMR.

Each pillar owns a layer of the central dogma: NCBI the gene/transcript, UniProt
the protein's sequence and annotation, the PDB its folded structure.

```mermaid
flowchart LR
  NCBI["NCBI: GenBank / RefSeq / Gene"] -->|encodes| UP["UniProt: protein sequence + function"]
  UP -->|folds into| PDB["PDB: 3D structure"]
  NCBI -. cross-refs .- UP
  UP -. cross-refs .- PDB
```

They are deeply cross-linked: a UniProt entry lists the GenBank/RefSeq
nucleotides that encode it and the PDB structures that contain it, so you can
walk from a gene to a structure without leaving the web. Coverage is uneven,
though — far more sequences are known than structures, a gap that drives
structure prediction (covered in the Advanced course).

**Next:** accessions, versions and the IDs that name every record.
