
# Signal transduction and dose-response

Cells sense their environment through **receptors** that convert an extracellular
ligand into an intracellular response. Two dominant classes:

- **G-protein-coupled receptors (GPCRs)**: ligand binding activates a
  heterotrimeric G protein, which modulates effectors (adenylyl cyclase ->
  cAMP -> PKA) — a fast, amplifying cascade.
- **Receptor tyrosine kinases (RTKs)**: ligand-induced dimerisation triggers
  autophosphorylation and the Ras–MAPK and PI3K–Akt pathways controlling growth.

```mermaid
flowchart LR
  LIG["Ligand"] --> REC["Receptor (GPCR / RTK)"]
  REC --> XDUCE["Transducer (G protein / kinase)"]
  XDUCE --> SEC["Second messenger (cAMP, Ca2+, IP3)"]
  SEC --> RESP["Cellular response"]
```

The **dose-response** of a receptor is sigmoidal on a log-dose axis. Fractional
occupancy follows the Hill equation; the **EC50** is the dose giving half-maximal
response and the **Hill coefficient** $n$ measures cooperativity:

```plot
{"title": "Sigmoidal dose-response (log dose)", "xLabel": "log dose", "yLabel": "fractional response", "xRange": [0, 10], "yRange": [0, 1], "grid": true, "functions": [{"expr": "1/(1+exp(-(x-5)))", "label": "response", "color": "#2563eb"}]}
```

**Amplification** is key: one active receptor activates many G proteins, each
making many cAMP molecules — a single hormone yields a large intracellular
signal. Termination (GTP hydrolysis, phosphodiesterases, phosphatases) resets
the system.

**Next:** the bioenergetics that powers all of this.
