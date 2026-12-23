
# The drug discovery pipeline

Bringing a new medicine to patients takes 10–15 years and often exceeds US$1–2
billion, with attrition at every stage. **Computer-aided drug design (CADD)**
aims to make the early stages faster, cheaper and more rational by predicting
which molecules are worth synthesising and testing.

The pipeline begins with **target identification and validation** — choosing a
protein (or nucleic acid) whose modulation should treat disease. **Hit
discovery** then finds molecules that bind that target, via high-throughput
screening (HTS) or *in silico* (virtual) screening. Promising **hits** are
optimised into **leads** with better potency and properties, then refined in
**lead optimisation** before **preclinical** animal studies and three phases of
**clinical trials** in humans.

```mermaid
flowchart LR
  T["Target ID & validation"] --> H["Hit discovery (HTS / virtual screening)"]
  H --> L["Hit-to-lead"]
  L --> LO["Lead optimisation"]
  LO --> PC["Preclinical (ADMET, tox)"]
  PC --> CT["Clinical trials I-III"]
  CT --> A["Regulatory approval"]
```

Attrition is brutal: of thousands of screened molecules, only one may reach the
market. Success probability compounds across stages, so even modest per-stage
gains multiply:

```plot
{"title": "Surviving compounds across pipeline stages", "xLabel": "stage number", "yLabel": "fraction surviving", "xRange": [0, 8], "yRange": [0, 1], "grid": true, "functions": [{"expr": "exp(-0.5*x)", "label": "fraction = exp(-0.5·stage)", "color": "#2563eb"}]}
```

**Next:** what makes a protein a good drug target.
