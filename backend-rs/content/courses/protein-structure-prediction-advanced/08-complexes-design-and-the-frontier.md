
# Complexes, design and the frontier

Single-chain prediction is largely solved; the frontier is interactions and
function. **AlphaFold-Multimer** and the three-track RoseTTAFold predict
**protein-protein complexes**, scored with interface metrics such as **ipTM**
and **DockQ**. **AlphaFold3** (2024) and RoseTTAFold All-Atom extend prediction
to **ligands, nucleic acids, ions and modifications**, using diffusion-style
generative decoders.

Prediction also enabled **de novo design**: **RFdiffusion** generates novel
backbones by denoising, and **ProteinMPNN** designs sequences that fold to a
target backbone, now experimentally validated for binders and enzymes. Open
questions remain: **conformational dynamics** and alternative states, **mutation
effects** (single structures miss subtle ΔΔG), and **orphan** sequences with
shallow MSAs where **protein language models** (ESMFold, OmegaFold) predict
structure from a single sequence.

```mermaid
flowchart TB
  PRED["Modern predictors"] --> CPLX["Complexes (ipTM, DockQ)"]
  PRED --> AA["All-atom: ligands, RNA/DNA"]
  PRED --> DESIGN["Design: RFdiffusion + ProteinMPNN"]
  PRED --> LM["Language models (ESMFold)"]
  LM --> ORPHAN["Orphan / shallow-MSA proteins"]
```

Language-model predictors trade some accuracy for speed and MSA-independence;
their accuracy versus model scale keeps rising but with diminishing returns:

```plot
{"title": "ESM accuracy vs model scale", "xLabel": "log parameters", "yLabel": "structure accuracy (0-1)", "xRange": [0, 10], "yRange": [0, 1], "grid": true, "functions": [{"expr": "0.9*x/(x+2)", "label": "accuracy", "color": "#dc2626"}]}
```

**Next:** the final assessment.
