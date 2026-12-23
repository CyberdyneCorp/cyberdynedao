
# AI structure prediction: AlphaFold and beyond

In 2020 **AlphaFold2** achieved near-experimental accuracy at CASP14, transforming
the field. It predicts structure directly from sequence using a deep network, with no
explicit force field, by learning from the PDB and from **evolutionary information**.

The central input is a **multiple sequence alignment (MSA)**: co-evolving residue
pairs signal spatial contacts. AlphaFold2's **Evoformer** processes the MSA and a
pairwise residue representation, and a **structure module** outputs 3D coordinates,
iterating by **recycling**. It reports per-residue confidence as **pLDDT** and
inter-domain confidence as **PAE**. Related systems include **RoseTTAFold**, the
**ESMFold** language-model approach (no MSA needed), and **AlphaFold3** /
**AlphaFold-Multimer** for complexes, nucleic acids and ligands. Caveats remain:
single static conformations, weaker results for orphan sequences, disorder and the
effects of point mutations.

```mermaid
flowchart LR
  SEQ["Query sequence"] --> MSA["Build MSA + templates"]
  MSA --> EVO["Evoformer: MSA + pair repr."]
  EVO --> STRUCT["Structure module -> 3D"]
  STRUCT --> RECYC["Recycle (refine)"]
  RECYC --> CONF["pLDDT / PAE confidence"]
```

Prediction accuracy improves with the **depth of the MSA** — more diverse homologs
give stronger co-evolution signal — but with diminishing returns once the alignment
is deep enough:

```plot
{"title": "Predicted accuracy vs MSA depth (stylised)", "xLabel": "effective MSA depth (log-scaled)", "yLabel": "relative accuracy", "xRange": [0, 8], "yRange": [0, 1.2], "grid": true, "functions": [{"expr": "x/(x+1)", "label": "saturating gain from more homologs", "color": "#16a34a"}]}
```

**Next:** fixing the hardest parts of a model — loops and side chains.
