
# Hybridization thermodynamics and Tm

Two complementary strands anneal when base pairing and stacking lower the free
energy: $\Delta G = \Delta H - T\Delta S$. Duplex formation is enthalpically
favourable ($\Delta H < 0$) but entropically costly, so it is favoured at low
temperature. The **melting temperature** $T_m$ is where half the strands are
paired ($\Delta G = 0$, i.e. $T_m = \Delta H / \Delta S$).

```mermaid
flowchart LR
  SS["Single strands"] -->|cool / anneal| DS["Duplex (lower G)"]
  DS -->|heat / denature| SS
  GC["High GC content"] --> HIGH["Higher Tm"]
  SALT["Higher salt"] --> HIGH
```

For short oligonucleotides a useful rule of thumb is the **Wallace rule**,
$T_m \approx 2(A+T) + 4(G+C)$ in °C, reflecting the extra hydrogen bond in G-C
pairs. $T_m$ also rises with **salt concentration** (screening backbone charge)
and with sequence length. The fraction of duplex versus temperature is a sharp
sigmoid centred on $T_m$:

```plot
{"title": "Hybridization melting profile", "xLabel": "temperature (relative)", "yLabel": "fraction duplex", "xRange": [0, 10], "yRange": [0, 1], "grid": true, "functions": [{"expr": "1/(1+exp((x-5)))", "label": "fraction paired", "color": "#2563eb"}]}
```

Designing primers and probes means tuning length and GC to hit a target $T_m$ —
the foundation of PCR, microarrays and FISH.

**Next:** amplifying DNA with PCR.
