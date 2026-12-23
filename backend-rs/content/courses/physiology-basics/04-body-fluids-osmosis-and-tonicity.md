
# Body fluids, osmosis and tonicity

Roughly **60%** of an adult's mass is water, split into the **intracellular
fluid** (ICF, ~2/3) and **extracellular fluid** (ECF, ~1/3); the ECF further
divides into **interstitial fluid** and **plasma**. The ICF is K⁺-rich; the ECF
is Na⁺-rich. The Na⁺/K⁺-ATPase maintains this asymmetry.

Water crosses membranes by **osmosis**, moving toward higher solute
concentration through **aquaporins**. **Osmolarity** counts all solute
particles; **tonicity** counts only solutes that cannot cross the membrane and
therefore drive net water movement. A cell in a **hypotonic** solution swells; in
a **hypertonic** solution it shrinks; in an **isotonic** (~290 mOsm/kg) solution
its volume is stable.

Net filtration across capillaries follows the **Starling equation**, balancing
hydrostatic and oncotic pressures:

$$J_v=K_f\,\big[(P_c-P_i)-\sigma(\pi_c-\pi_i)\big]$$

```mermaid
flowchart TB
  TBW[Total body water ~60%] --> ICF[Intracellular ~2/3]
  TBW --> ECF[Extracellular ~1/3]
  ECF --> ISF[Interstitial]
  ECF --> PL[Plasma]
```

```plot
{"title": "Cell volume vs external tonicity", "xLabel": "external osmolality (relative)", "yLabel": "relative cell volume", "xRange": [0.5,3], "yRange": [0,2], "grid": true, "functions": [{"expr": "1/x", "label": "volume ~ 1/osmolality", "color": "#16a34a"}]}
```

**Next:** how cells communicate.
