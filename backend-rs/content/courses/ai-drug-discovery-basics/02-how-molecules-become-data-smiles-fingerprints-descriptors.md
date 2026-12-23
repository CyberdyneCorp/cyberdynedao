# How molecules become data: SMILES, fingerprints, descriptors

Before a model can learn, a molecule must be encoded numerically. Three
representations dominate.

**SMILES** (Simplified Molecular-Input Line-Entry System) is a text string:
ethanol is `CCO`, aspirin is `CC(=O)OC1=CC=CC=C1C(=O)O`. SMILES is compact and
sequence-models (RNNs, transformers) read it directly.

**Fingerprints** are fixed-length bit vectors. An **ECFP / Morgan fingerprint**
hashes circular atom neighborhoods of a given radius into bits, so two molecules
with overlapping substructures share set bits. **Tanimoto similarity** between
fingerprints $A$ and $B$ is

$$T(A,B) = \frac{|A \cap B|}{|A \cup B|}$$

**Descriptors** are computed physicochemical numbers — molecular weight, logP,
hydrogen-bond donors/acceptors, topological polar surface area (TPSA).

```mermaid
flowchart LR
  M[Molecule] --> S[SMILES string]
  M --> F[ECFP fingerprint bits]
  M --> D[Descriptors MW, logP, TPSA]
  S --> ML[Model input]
  F --> ML
  D --> ML
```

RDKit is the standard open-source toolkit for generating all three. The choice
of representation often matters as much as the model.

**Next:** what activity prediction actually means.
