# Protein structure prediction and AI-driven drug discovery

Most drugs work by binding a **protein target** - an enzyme or receptor -
and a protein's **3D shape** determines what binds it. For fifty years,
predicting that shape from the amino-acid sequence was biology's grand
challenge (the **protein folding problem**). Experimental structures come
from slow X-ray crystallography or cryo-EM; most proteins had none.

In 2020, **DeepMind's AlphaFold 2** effectively solved single-chain
prediction at the CASP14 assessment, reaching near-experimental accuracy
from sequence alone. It combines a **multiple sequence alignment** (which
co-evolving residues reveal contacts) with an attention-based
**Evoformer** and a structure module that outputs 3D coordinates, plus a
per-residue confidence score (**pLDDT**). The **AlphaFold Protein
Structure Database** then released predicted structures for over 200
million proteins - nearly every known protein. **AlphaFold 3** (2024)
extended this to complexes of proteins with ligands, nucleic acids and
ions - directly relevant to drug binding.

Why this matters for a chemical engineer in drug discovery: a reliable
structure unlocks **structure-based drug design**.

```mermaid
graph TD
    SEQ["Protein sequence"] --> MSA["Multiple sequence alignment"]
    MSA --> AF["AlphaFold Evoformer"]
    AF --> STRUCT["Predicted 3D structure"]
    STRUCT --> DOCK["Molecular docking"]
    LIB["Molecule library"] --> DOCK
    DOCK --> HITS["Ranked binders"]
    HITS --> GEN["Generative design in pocket"]
    GEN --> DMT["Design make test"]
    DMT --> LIB
```

The AI-driven discovery pipeline chains everything in this course:

- **Target structure** - AlphaFold (or experiment) gives the binding site.
- **Virtual screening / docking** - **molecular docking** poses each
  candidate in the pocket and scores the fit, ranking millions in silico.
- **Property and ADMET filtering** - the QSAR/GNN models predict potency,
  solubility and toxicity to triage hits.
- **Generative design** - generative models grow or optimize molecules
  directly for that pocket (structure-based generation).
- **Design-make-test** - the best candidates are synthesized and assayed;
  results retrain the models. Increasingly this loop runs in **self-
  driving labs** with robotic synthesis.

A simple hit-triage rule combining docking with drug-likeness:

```python
def is_promising(mol):
    dock = docking_score(mol, pocket="target.pdb")   # more negative = tighter
    tox  = admet_model.predict_toxicity(mol)         # 0..1 risk
    return dock < -8.0 and tox < 0.3 and lipinski_ok(mol)
```

None of this replaces the wet lab - predictions still need experimental
validation, and biology is full of surprises. But the shift is real: AI
compresses discovery from years of blind screening to a guided, in-silico-
first search. Companies from Isomorphic Labs to Recursion now build drug
pipelines around exactly this stack.

Remember: AlphaFold turned "we cannot see the target" into "here is its
structure", and that unlocks a computational discovery loop - predict the
structure, dock and screen, generate and optimize, then make and test.
