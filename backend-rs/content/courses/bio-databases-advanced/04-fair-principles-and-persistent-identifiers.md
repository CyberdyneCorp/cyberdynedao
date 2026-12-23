
# FAIR principles and persistent identifiers

The **FAIR** principles define good data stewardship: data should be
**Findable** (rich metadata, a globally unique persistent ID, indexed),
**Accessible** (retrievable by that ID over an open protocol, with metadata
outliving the data), **Interoperable** (using shared vocabularies and formats,
e.g. GO and ontologies), and **Reusable** (clear provenance and a usage
licence). Crucially, FAIR targets **machines** as much as humans — automated
pipelines must be able to find and combine datasets without manual help.

```mermaid
flowchart LR
  F["Findable: PID + metadata"] --> A["Accessible: open protocol"]
  A --> I["Interoperable: shared vocabularies"]
  I --> R["Reusable: provenance + licence"]
```

The keystone is the **persistent identifier (PID)**: a **DOI**, **accession**,
or **ORCID** (for people) that resolves to the resource even when URLs change.
Compact, resolvable IDs via **identifiers.org**/MIRIAM (`uniprot:P68871`)
support cross-resource linking; data deposited in **INSDC**, the PDB or
**Zenodo** acquires a citable PID by design.

FAIR is explicitly **not** the same as "open" — sensitive human genomic data can
be FAIR yet **controlled-access** (e.g. via dbGaP/EGA), where authorisation
gates retrieval but findability and standards still apply. Funders and journals
now mandate FAIR **data-management plans**, making this stewardship a routine
part of the scientific workflow rather than an afterthought.

**Next:** the storage and infrastructure that hold petabyte-scale archives.
