
# AlphaFold2: end-to-end structure prediction

**AlphaFold2 (AF2)**, which won **CASP14** in 2020, replaced the multi-stage
pipeline with an **end-to-end** neural network trained from sequence and MSA
directly to atomic coordinates. Two modules define it: the **Evoformer**, a deep
attention stack that jointly reasons over the MSA and a residue-pair
representation, and the **structure module**, which produces 3D coordinates and
iteratively refines them by **recycling** the outputs back into the network.

Key innovations include **triangle attention** on the pair representation
(enforcing geometric consistency of distances), an **invariant point attention**
in the structure module that operates in 3D frames, and end-to-end training
against the true structure with the **FAPE** (frame-aligned point error) loss.

```mermaid
flowchart LR
  SEQ["Sequence + MSA + templates"] --> EVO["Evoformer (MSA + pair)"]
  EVO --> SM["Structure module (IPA)"]
  SM --> COORD["3D coordinates"]
  COORD -->|recycle| EVO
  COORD --> CONF["Per-residue confidence (pLDDT)"]
```

CASP14 backbone accuracy (median **GDT_TS** ~92) was close to experimental,
a step change over previous CASPs. Accuracy still depends on MSA depth, rising
and then saturating as more homologs are available:

```plot
{"title": "AF2 accuracy vs MSA depth", "xLabel": "log effective sequences", "yLabel": "GDT_TS (0-1)", "xRange": [0, 10], "yRange": [0, 1], "grid": true, "functions": [{"expr": "0.95/(1+exp(-(x-3)))", "label": "GDT_TS", "color": "#2563eb"}]}
```

**Next:** RoseTTAFold's three-track architecture.
