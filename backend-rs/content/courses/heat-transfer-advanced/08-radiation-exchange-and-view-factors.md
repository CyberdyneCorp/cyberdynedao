
# Radiation exchange and view factors

Between multiple surfaces, radiation depends on geometry through the **view
factor** $F_{ij}$ — the fraction of radiation leaving surface $i$ that strikes
$j$. Two rules: **reciprocity** $A_i F_{ij} = A_j F_{ji}$ and the **summation
rule** $\sum_j F_{ij} = 1$ for an enclosure.

For an enclosure of diffuse-gray surfaces, the **radiosity network** uses surface
resistances $(1-\varepsilon_i)/(\varepsilon_i A_i)$ and space resistances
$1/(A_i F_{ij})$, solved exactly like a resistor network with blackbody emissive
powers $E_b = \sigma T^4$ as the "potentials". For two large parallel plates,

$$q_{12} = \frac{\sigma A (T_1^4 - T_2^4)}{1/\varepsilon_1 + 1/\varepsilon_2 - 1}.$$

**Radiation shields** (extra low-emissivity sheets) add resistances in series and
sharply cut net exchange — the principle behind multilayer insulation on
satellites.

```mermaid
flowchart LR
  E1["E_b1 = sigma T1^4"] --> SR1["surface R1"]
  SR1 --> J1["radiosity J1"]
  J1 --> SPACE["space R = 1/(A F12)"]
  SPACE --> J2["radiosity J2"]
  J2 --> SR2["surface R2"]
  SR2 --> E2["E_b2 = sigma T2^4"]
```

```python
sigma = 5.67e-8
eps1, eps2, A = 0.8, 0.5, 2.0
T1, T2 = 800.0, 500.0            # kelvin, parallel plates
q = sigma * A * (T1**4 - T2**4) / (1/eps1 + 1/eps2 - 1)
print(f"net radiative exchange = {q/1000:.2f} kW")
```

**Next:** optimizing thermal designs with simulation and ML.
