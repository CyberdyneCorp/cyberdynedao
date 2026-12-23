
# LLM and multimodal copilots for CAD

The newest layer turns natural language into design. **Large language models
(LLMs)** and **multimodal models** translate a prompt — "a lightweight bracket
that bolts to this plate and carries 500 N downward" — into a parametric script,
a feature recipe, or constraints fed to a generative engine. The model acts as a
**copilot**: the engineer states intent in words and sketches; the model emits
CAD operations.

Practical patterns:

- **Code generation** — the LLM writes CAD-API / scripting code (Onshape
  FeatureScript, CadQuery, pythonOCC) that builds the model deterministically.
- **Tool use / function calling** — the model calls solver and CAD functions and
  reasons over returned metrics.
- **Multimodal input** — sketches, reference images and drawings condition the
  output (text-and-image to geometry).
- **Retrieval-augmented** — ground generation in a company's standards and parts
  library to keep designs valid.

Code-generation from intent is the most reliable today because the geometry is
produced by deterministic CAD kernels, not the model's pixels:

```python
# An LLM emits CadQuery-style code from "bracket: 80x40, two M6 holes, 8 mm thick"
import cadquery as cq   # illustrative; runs in a CAD-scripting environment

def bracket(length=80, width=40, thick=8, hole_d=6.6, pitch=50):
    return (cq.Workplane("XY")
            .box(length, width, thick)
            .faces(">Z").workplane()
            .pushPoints([(-pitch/2, 0), (pitch/2, 0)])
            .hole(hole_d))                       # parametric, regenerates on edit

model = bracket()                                # deterministic geometry from intent
```

Capability is rising fast, but so is the need for verification — generated designs
must still pass FEA and the manufacturing rules.

```mermaid
flowchart LR
  NL["Natural-language intent + sketch"] --> LLM["LLM / multimodal copilot"]
  LLM --> CODE["CAD-API code / constraints"]
  RAG["Standards + parts library"] -.->|"retrieval-augmented"| LLM
  CODE --> KERNEL["Deterministic CAD kernel"]
  KERNEL --> GEOM["Parametric geometry"]
  GEOM --> CHECK["FEA + manufacturing verification"]
```

**Next:** automatically evaluating and selecting the best candidates.
