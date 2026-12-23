# Vapor-liquid equilibrium (Raoult's law, activity coefficients)

**Vapor-liquid equilibrium (VLE)** is the workhorse of separations. It
relates the vapor composition y to the liquid composition x for each
species. The simplest model is **Raoult's law**, valid for **ideal**
mixtures of similar molecules:

```text
Raoult's law (ideal liquid):

y_i * P = x_i * P_i_sat(T)

y_i        vapor mole fraction
x_i        liquid mole fraction
P          total pressure
P_i_sat(T) pure-component vapor pressure at T
```

The **vapor pressure** P_sat comes from the **Antoine equation**, a
correlation fit to data:

```text
Antoine equation:

log10(P_sat) = A - B / (T + C)

A, B, C are tabulated constants per compound (watch the units and the
log base - they vary by source).
```

The ratio that separation columns care about is the **K-value** and the
**relative volatility** alpha, which measures how much easier one component
is to boil off than another:

```text
K_i = y_i / x_i                        (distribution ratio)
alpha_12 = K_1 / K_2                    (relative volatility)

alpha near 1  -> hard to separate (needs many stages)
alpha large   -> easy separation
```

Real mixtures of dissimilar molecules (alcohol + water, for instance)
**deviate** from Raoult's law. We correct the liquid side with an
**activity coefficient** gamma from a model such as **Wilson, NRTL, or
UNIQUAC**:

```text
Modified Raoult's law (non-ideal liquid):

y_i * P = x_i * gamma_i * P_i_sat(T)

gamma_i = 1      ideal (Raoult recovered)
gamma_i > 1      positive deviation (can form a minimum-boiling azeotrope)
```

Strong deviations create **azeotropes** - compositions where vapor and
liquid are identical, so ordinary distillation cannot cross them (e.g.
ethanol-water at about 95.6 percent ethanol). Choosing the right gamma
model (NRTL, UNIQUAC) is the single most important thermodynamic decision
when you build a distillation model in Aspen or DWSIM.

```mermaid
graph LR
    T["Temperature"] --> PSAT["Antoine gives P sat"]
    PSAT --> RAOULT["Raoult y P equals x P sat"]
    RAOULT --> IDEALVLE["Ideal VLE and K values"]
    NONIDEAL["Dissimilar molecules"] --> GAMMA["Activity coefficient gamma"]
    GAMMA --> MODVLE["Modified Raoult and azeotropes"]
```

Remember: VLE links y to x; Raoult's law handles ideal mixtures, and an
**activity coefficient** from NRTL or UNIQUAC handles the real, non-ideal
ones - including the azeotropes that limit what distillation can do.
