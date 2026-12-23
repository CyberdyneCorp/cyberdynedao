
# What is cheminformatics and why it exists

**Cheminformatics** is the science of representing, storing, searching and
analysing chemical information with computers. It emerged because chemistry
became a data discipline: vendor catalogues list millions of compounds,
high-throughput screening assays test hundreds of thousands of molecules, and
public collections such as **PubChem** and **ChEMBL** hold tens of millions of
structures with measured properties. No chemist can inspect that by hand.

The field sits at the intersection of **chemistry, computer science and
statistics**. Its central problems are: how to encode a molecule unambiguously,
how to search a database for substructures, how to measure whether two
molecules are *similar*, and how to predict properties (solubility, toxicity,
binding affinity) from structure alone — a programme known as **QSAR**
(quantitative structure–activity relationship).

A key idea is that growth in chemical data outpaces our ability to test
compounds in the lab, so computational triage becomes essential.

```mermaid
flowchart LR
  A[Molecular structure] --> B[Encoding: SMILES / graph]
  B --> C[Descriptors & fingerprints]
  C --> D[Similarity & search]
  C --> E[QSAR / ML models]
  D --> F[Hit selection]
  E --> F
```

The enumerated, *drug-like* chemical space is estimated near $10^{60}$
molecules — far too many to synthesise — so the field is fundamentally about
choosing the few worth making.

**Next:** how a molecule becomes a graph of atoms and bonds.
