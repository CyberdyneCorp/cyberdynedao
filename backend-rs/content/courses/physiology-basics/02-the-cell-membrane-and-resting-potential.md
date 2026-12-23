
# The cell membrane and resting potential

Every cell is bounded by a **phospholipid bilayer** studded with proteins. The
bilayer is nearly impermeable to ions, so transport depends on **channels**
(passive, down gradients) and **pumps** (active, against gradients). The master
pump is the **Na⁺/K⁺-ATPase**, which exports 3 Na⁺ and imports 2 K⁺ per ATP,
building the gradients that power most of physiology.

At rest the membrane is most permeable to **K⁺** (through leak channels), so the
**resting membrane potential** (about −70 mV in neurons) sits close to the
potassium equilibrium potential given by the **Nernst equation**:

$$E_{ion}=\frac{RT}{zF}\ln\frac{[ion]_{out}}{[ion]_{in}}$$

When several ions contribute, the **Goldman–Hodgkin–Katz** equation weights each
by its permeability. The pump is also slightly **electrogenic**, adding a few
millivolts of hyperpolarisation.

```mermaid
flowchart LR
  ATP[ATP] --> P[Na/K-ATPase]
  P -->|3 Na out| OUT[Outside]
  P -->|2 K in| IN[Inside]
  IN --> G[K gradient] --> RMP[Resting potential ~ -70 mV]
```

```plot
{"title": "Nernst potential for K+ vs external K+", "xLabel": "external K+ (relative)", "yLabel": "E_K (relative, log term)", "xRange": [0.1,10], "yRange": [-3,3], "grid": true, "functions": [{"expr": "log(x)", "label": "RT/F * ln([K]out/[K]in)", "color": "#2563eb"}]}
```

**Next:** body fluids, osmosis and tonicity.
