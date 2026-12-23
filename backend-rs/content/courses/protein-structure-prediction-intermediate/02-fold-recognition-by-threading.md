
# Fold recognition by threading

When sequence similarity is too low for homology modeling, **threading** (fold
recognition) asks a different question: which known fold best accommodates this
sequence? The query is **threaded** onto each template fold and scored with
**knowledge-based statistical potentials** that capture how well each residue
fits its predicted environment (buried/exposed, secondary structure, contacts).

The score combines a **mean-force potential** derived from observed
residue-residue contact frequencies in the PDB (via the **inverse Boltzmann**
relation) with sequence-profile and secondary-structure agreement. Methods such
as **I-TASSER**, **RaptorX** and **Phyre2** rank templates and build full models.

```mermaid
flowchart LR
  QUERY["Query (no clear homolog)"] --> LIB["Fold library (templates)"]
  LIB --> THREAD["Thread query onto each fold"]
  THREAD --> POT["Statistical potential scoring"]
  POT --> RANK["Rank folds"]
  RANK --> MODEL["Build best model"]
```

The inverse Boltzmann relation turns observed frequencies into pseudo-energies:
$E(r) = -kT \ln\!\left(\frac{p_{obs}(r)}{p_{ref}(r)}\right)$. Pairs observed more
often than a reference state get favourable (negative) energy. Contact
preference falls off with distance, which we can sketch as an exponential decay:

```plot
{"title": "Contact potential vs residue separation", "xLabel": "distance (Å)", "yLabel": "interaction energy (arb.)", "xRange": [3, 12], "yRange": [0, 10], "grid": true, "functions": [{"expr": "10*exp(-0.4*x)", "label": "favourability", "color": "#16a34a"}]}
```

**Next:** predicting secondary structure.
