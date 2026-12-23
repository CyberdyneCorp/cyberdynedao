# Reaction rate and rate laws

The **rate of reaction** is how fast moles of a species are consumed or
formed per unit volume per unit time. For a species A it is written
`-r_A` (the minus sign because A is consumed). It is an **intensive**
quantity: it describes the chemistry at a point, independent of reactor
size or type. Sizing any reactor starts with knowing `-r_A`.

For a reaction `A + B -> products`, the **rate law** usually takes a
power-law form:

```text
-r_A = k * C_A^a * C_B^b

  -r_A : rate of consumption of A   [mol / (L . s)]
  k    : rate constant (temperature dependent)
  C_A  : concentration of A         [mol / L]
  a, b : reaction orders (found by experiment, NOT the stoichiometry)
  overall order n = a + b
```

The **orders are empirical** - you measure them; you do not read them off
the balanced equation. A reaction can be first order in A, zero order in
B, or have fractional or negative orders.

The rate constant `k` carries the temperature dependence through the
**Arrhenius equation**:

```text
k = A * exp(-E_a / (R * T))

  A    : pre-exponential (frequency) factor
  E_a  : activation energy   [J / mol]
  R    : 8.314 J / (mol . K)
  T    : absolute temperature [K]
```

A useful rule of thumb near room temperature: a 10 K rise roughly doubles
`k` for a typical activation energy. Plotting `ln(k)` against `1/T` gives a
straight line of slope `-E_a / R` - the standard way to extract `E_a` from
data:

```python
import numpy as np

R = 8.314  # J/(mol K)
T = np.array([300.0, 320.0, 340.0, 360.0])       # K
k = np.array([0.011, 0.028, 0.065, 0.14])        # 1/s

slope, intercept = np.polyfit(1.0 / T, np.log(k), 1)
E_a = -slope * R          # J/mol
A = np.exp(intercept)     # 1/s
print(f"E_a = {E_a/1000:.1f} kJ/mol,  A = {A:.3e} 1/s")
```

```mermaid
graph LR
    T["Temperature"] --> K["Rate constant k via Arrhenius"]
    C["Concentrations"] --> RATE["Rate minus r A"]
    K --> RATE
    ORDER["Reaction orders from experiment"] --> RATE
    RATE --> DESIGN["Feeds every reactor design equation"]
```

Remember: the rate law `-r_A = k(T) . f(C)` is the input to all reactor
design. Concentration sets the composition dependence; Arrhenius sets the
temperature dependence; both are found from experiment.
