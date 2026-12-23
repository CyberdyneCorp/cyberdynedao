# Cheminformatics and molecular representations

To let a computer reason about **molecules**, you must represent them as
data. **Cheminformatics** is the discipline of encoding, storing,
searching and computing over chemical structures - the bridge between
chemistry and machine learning.

The most common text representation is **SMILES** (Simplified Molecular
Input Line Entry System): a compact ASCII string for a molecule's graph.

```text
Ethanol         CCO
Benzene         c1ccccc1
Acetic acid     CC(=O)O
Aspirin         CC(=O)Oc1ccccc1C(=O)O
Caffeine        Cn1cnc2c1c(=O)n(C)c(=O)n2C
```

Atoms are letters; lowercase means aromatic; branches use parentheses;
ring-closure digits pair bonded atoms. Because one molecule can have many
valid SMILES, a **canonical SMILES** algorithm gives each structure a
single unique string. Related formats: **InChI** (a standardized IUPAC
identifier) and **InChIKey** (a fixed-length hash for database lookup).

For machine learning, molecules become fixed-length **descriptors** or
**fingerprints**:

- **Descriptors** - computed physicochemical numbers: molecular weight,
  **logP** (lipophilicity), topological polar surface area (**TPSA**),
  hydrogen-bond donors and acceptors, rotatable bonds. These underlie
  rules of thumb like **Lipinski's rule of five** for oral drugs.
- **Fingerprints** - bit vectors encoding which substructures are present.
  **Morgan / ECFP** fingerprints hash circular atom neighborhoods into a
  binary vector; molecular similarity is then the **Tanimoto** coefficient
  between two bit vectors.

Using **RDKit**, the standard open-source cheminformatics toolkit:

```python
from rdkit import Chem
from rdkit.Chem import Descriptors, AllChem, DataStructs

mol = Chem.MolFromSmiles("CC(=O)Oc1ccccc1C(=O)O")   # aspirin
print("MW   :", round(Descriptors.MolWt(mol), 1))    # 180.2
print("logP :", round(Descriptors.MolLogP(mol), 2))  # ~1.31
print("HBD  :", Descriptors.NumHDonors(mol))         # 1

# ECFP4 fingerprint and Tanimoto similarity to another molecule
fp1 = AllChem.GetMorganFingerprintAsBitVect(mol, radius=2, nBits=2048)
fp2 = AllChem.GetMorganFingerprintAsBitVect(
    Chem.MolFromSmiles("CC(=O)Oc1ccccc1"), 2, 2048)
print("Tanimoto:", round(DataStructs.TanimotoSimilarity(fp1, fp2), 3))
```

More expressive still, a **molecular graph** (atoms as nodes, bonds as
edges) feeds a **graph neural network** that learns its own
representation - the frontier we build on in later lessons.

```mermaid
graph LR
    MOL["Molecule structure"] --> SMILES["SMILES string"]
    SMILES --> CANON["Canonical SMILES or InChI"]
    MOL --> DESC["Descriptors MW logP TPSA"]
    MOL --> FP["Morgan ECFP fingerprint"]
    MOL --> GRAPH["Molecular graph"]
    FP --> TANI["Tanimoto similarity"]
    GRAPH --> GNN["Graph neural network"]
```

Remember: a molecule is a graph. SMILES writes it as text, descriptors and
fingerprints turn it into a vector, and graph learning lets the model
build its own - all so machines can search and predict chemistry.
