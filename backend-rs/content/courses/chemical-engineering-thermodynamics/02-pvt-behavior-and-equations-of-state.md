# PVT behavior and equations of state

A fluid's **pressure, molar volume, and temperature** (PVT) are linked by
an **equation of state (EOS)**. The simplest is the **ideal gas law**,
`PV = RT`, valid only at low pressure and high temperature where molecules
are far apart and do not interact. Real fluids deviate, and the deviation
is captured by the **compressibility factor** Z:

```text
Z = PV / (RT)

Z = 1      ideal gas
Z < 1      attractive forces dominate (near condensation)
Z > 1      repulsive forces dominate (high pressure)
```

For real fluids, **cubic equations of state** add a repulsive (volume) and
an attractive term. The **van der Waals** equation was first; modern
process simulators default to **Soave-Redlich-Kwong (SRK)** and
**Peng-Robinson (PR)**, which predict vapor and liquid densities and
vapor pressures well for hydrocarbons and light gases:

```text
Peng-Robinson:

P = RT / (V - b)  -  a(T) / (V*(V + b) + b*(V - b))

a(T) captures attraction (depends on Tc, Pc, acentric factor omega)
b    captures molecular volume (depends on Tc, Pc)
```

The **critical point** (Tc, Pc) is where the vapor and liquid become
indistinguishable; the **acentric factor** omega measures how non-spherical
a molecule is. These constants let one EOS describe many species.

The **principle of corresponding states** says fluids at the same
**reduced** conditions `Tr = T/Tc` and `Pr = P/Pc` have roughly the same
Z. This underlies generalized charts and the parameters in cubic EOS.

```mermaid
graph TD
    PVT["Measured P V and T"] --> IDEAL["Ideal gas PV equals RT"]
    IDEAL --> DEV["Real fluid deviates"]
    DEV --> Z["Compressibility factor Z"]
    DEV --> CUBIC["Cubic EOS SRK or PR"]
    CUBIC --> CONST["Uses Tc Pc and omega"]
    CONST --> CORR["Corresponding states"]
```

Remember: the ideal gas law is the starting point, and a cubic EOS such as
Peng-Robinson is what a simulator actually uses to get real densities,
enthalpies, and phase behavior.
