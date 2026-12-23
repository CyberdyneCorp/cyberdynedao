
# Stereolithography (SLA/DLP)

**Vat photopolymerization** cures a liquid **photopolymer resin** with UV light.
In laser **SLA** a galvanometer traces each layer point by point; in **DLP** a
projector flashes a whole layer at once; **masked SLA (mSLA)** uses an LCD mask
over a UV array. Because the spot/pixel is tiny, SLA resolves features far finer
than FFF (25-100 μm layers, sharp edges), at the cost of messy post-processing.

```mermaid
flowchart TB
  RES["Resin vat"] --> EXPOSE["UV exposure cures one layer"]
  EXPOSE --> LIFT["Build platform lifts / peels"]
  LIFT --> RECOAT["Fresh resin flows under part"]
  RECOAT --> EXPOSE
  LIFT --> WASH["Wash (IPA) -> UV post-cure"]
```

Curing follows the **Jacobs working-curve** equation: the cure depth $C_d$ grows
logarithmically with the exposure energy $E$ relative to the resin's critical
energy $E_c$, scaled by the penetration depth $D_p$:

$$C_d = D_p \, \ln\!\left(\frac{E}{E_c}\right).$$

You set exposure so $C_d$ slightly exceeds the layer thickness for good layer
bonding without over-curing. The log shape means doubling exposure adds only a
fixed $D_p\ln 2$ of depth:

```plot
{"title": "Jacobs working curve: cure depth vs exposure", "xLabel": "exposure E (mJ/cm^2)", "yLabel": "cure depth Cd (mm)", "xRange": [5, 60], "yRange": [0, 0.5], "grid": true, "functions": [{"expr": "0.14*log(x/8)", "label": "Cd = Dp ln(E/Ec), Dp = 0.14 mm, Ec = 8", "color": "#16a34a"}]}
```

Workflow: print -> wash in isopropanol -> remove supports -> **UV post-cure** to
reach full mechanical properties.

**Next:** the digital thread — from CAD model to printable G-code.
