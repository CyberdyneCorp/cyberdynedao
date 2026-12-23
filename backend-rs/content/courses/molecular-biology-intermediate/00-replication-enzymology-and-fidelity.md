
# Replication enzymology and fidelity

Replication is carried out by a coordinated machine, the **replisome**.
**Helicase** unwinds the duplex; **single-strand binding (SSB) proteins** keep
strands apart; **topoisomerase** relieves the torsional strain ahead of the fork;
**primase** lays short RNA primers; and **DNA polymerase** (Pol III in *E. coli*,
Pol $\delta$/$\epsilon$ in eukaryotes) extends them 5'->3'.

```mermaid
flowchart LR
  TOPO["Topoisomerase relieves supercoils"] --> HEL["Helicase"]
  HEL --> SSB["SSB proteins"]
  SSB --> PRIM["Primase"]
  PRIM --> POL["DNA polymerase + clamp"]
  POL --> EXO["3'->5' proofreading exonuclease"]
```

**Fidelity** comes from three layers: base-pairing geometry (~$10^{-5}$ errors),
**proofreading** by the polymerase's 3'->5' exonuclease (another ~$10^{2}$), and
**mismatch repair** afterward (another ~$10^{2}$–$10^{3}$), giving an overall
error rate near $10^{-9}$–$10^{-10}$ per base.

Because each layer multiplies the accuracy, the residual error per base falls
steeply (roughly exponentially) as proofreading and repair are added:

```plot
{"title": "Residual error rate vs fidelity layers", "xLabel": "fidelity stages applied", "yLabel": "relative error rate", "xRange": [0, 10], "yRange": [0, 1], "grid": true, "functions": [{"expr": "exp(-1*x)", "label": "compounding accuracy", "color": "#dc2626"}]}
```

**Next:** the kinetics of making RNA.
