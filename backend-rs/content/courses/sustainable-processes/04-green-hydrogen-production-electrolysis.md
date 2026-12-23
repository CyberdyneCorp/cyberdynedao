# Green hydrogen production (electrolysis)

Hydrogen is already a huge industrial commodity (ammonia, methanol,
refining), but today about 95 percent is **grey** - made by **steam methane
reforming (SMR)**, which emits roughly 9-10 kg CO2 per kg H2. Colour codes:

- **Grey** - SMR, CO2 vented.
- **Blue** - SMR with carbon capture (Lesson 3).
- **Green** - **water electrolysis** powered by renewable electricity: no
  direct CO2 at all.

Electrolysis splits water with electricity:

```text
Overall:   2 H2O --> 2 H2 + O2

Thermodynamics (25 C, per mole H2):
  Reversible cell voltage from Gibbs energy:
    E_rev = dG / (n * F)
          = 237,000 J/mol / (2 * 96,485 C/mol)
          = 1.23 V

  Thermoneutral voltage (includes the heat term dH):
    E_tn = dH / (n * F) = 285,800 / (2 * 96,485) = 1.48 V
```

Real cells run above 1.48 V because of **overpotentials** (kinetics,
resistance), so efficiency is what you get for that extra voltage. The main
technologies: **alkaline** (mature, cheap), **PEM** (proton exchange
membrane - responsive, pairs well with variable renewables), and
**solid-oxide (SOEC)** (high temperature, highest efficiency).

Sizing is direct from Faraday's law:

```python
# H2 output and energy for a PEM stack
F = 96485          # C/mol
n = 2              # electrons per H2
LHV_H2 = 33.3      # kWh per kg (lower heating value)

current = 20000    # A (stack)
V_cell = 1.9       # V per cell, real operating point
cells = 100

# mol H2 per second = I / (n*F); *1000 A same idea per stack
mol_per_s = current / (n * F)          # ~0.104 mol/s
kg_per_h = mol_per_s * 2.016 / 1000 * 3600   # ~0.75 kg/h per cell path

power_kW = current * V_cell * cells / 1000    # 380 kW
# Specific energy ~ V_cell / 1.23 * (39.4 kWh/kg HHV basis)
eff = 1.23 / V_cell                     # ~0.65 voltage efficiency
print(round(power_kW, 1), round(eff, 2))
```

```mermaid
graph LR
    REN["Renewable electricity"] --> STACK["Electrolyzer stack"]
    WATER["Purified water"] --> STACK
    STACK --> H2["Green hydrogen"]
    STACK --> O2["Oxygen byproduct"]
    H2 --> USE["Ammonia methanol or fuel"]
    STACK --> LOSS["Losses as heat from overpotential"]
```

Remember: green H2 needs about **50-55 kWh of clean electricity per kg**, so
its cost is dominated by electricity price and how many hours a year the
stack runs - which is why PEM's fast response to cheap renewable power
matters.
