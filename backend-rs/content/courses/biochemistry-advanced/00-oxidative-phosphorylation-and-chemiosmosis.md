
# Oxidative phosphorylation and chemiosmosis

Most cellular ATP is made by **oxidative phosphorylation**, where the NADH and
FADH₂ from catabolism are oxidised and their energy used to phosphorylate ADP.
Electrons pass down the **electron transport chain** (Complexes I–IV) in the
inner mitochondrial membrane, flowing toward oxygen — the terminal acceptor —
which is reduced to water. Because electrons move from low to high reduction
potential, each transfer is exergonic.

The key insight is **Peter Mitchell's chemiosmotic theory**: that released
energy is not used directly but to **pump protons** out of the matrix, creating
an electrochemical gradient — the **proton-motive force (PMF)**. Protons then
flow back through **ATP synthase** (Complex V), a rotary molecular motor whose
turning drives ADP + Pᵢ → ATP.

```mermaid
flowchart LR
  NADH["NADH / FADH2"] -->|"e- through I–IV"| O2["O2 → H2O"]
  NADH -->|"energy pumps H+"| PMF["Proton-motive force across membrane"]
  PMF -->|"H+ back through ATP synthase"| ATP["ATP"]
```

The PMF combines a pH difference and a membrane potential:
$\Delta p = \Delta\psi - \frac{2.3RT}{F}\,\Delta\mathrm{pH}$. Yields are
approximately 2.5 ATP per NADH and 1.5 per FADH₂. **Uncouplers** (e.g.
2,4-dinitrophenol, or thermogenin in brown fat) carry protons across the
membrane, dissipating the gradient as heat. ATP output rises with the proton
gradient but saturates as ATP synthase reaches its maximal rate:

```plot
{"title": "ATP synthesis rate vs proton-motive force", "xLabel": "proton-motive force (a.u.)", "yLabel": "ATP synthesis rate", "xRange": [0, 12], "yRange": [0, 10], "grid": true, "functions": [{"expr": "9*x/(3+x)", "label": "saturating ATP synthase", "color": "#2563eb"}]}
```

**Next:** how the whole body integrates these pathways across feeding and
fasting.
