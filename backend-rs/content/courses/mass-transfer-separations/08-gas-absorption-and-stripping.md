# Gas absorption and stripping

**Absorption** contacts a gas with a liquid **solvent** that preferentially
dissolves one component - scrubbing CO2 or H2S from natural gas with an
amine, or SO2 from a flue gas with water. **Stripping** is the reverse:
contacting a loaded liquid with a gas (steam, air, inert) to pull the
solute back out and regenerate the solvent. They are the same equipment
and math run in opposite directions.

The workhorse device is a **packed column**: liquid flows down over packing
(random rings or structured sheets from vendors like Sulzer or Koch), gas
flows up, and they meet **countercurrently** across a large wetted area.
Countercurrent flow keeps a driving force at both ends, which is why it
beats co-current.

A **mass balance** on the column gives the **operating line** - the
relation between the liquid composition x and the gas composition y at any
height. On dilute x-y coordinates it is a straight line of slope L/G:

```text
Operating line (solute balance around the top of an absorber):
  G(y - y_top) = L(x - x_top)   ->   y = (L/G) x + constant

  G = gas molar flow (solute-free basis)
  L = liquid molar flow (solute-free basis)
  L/G = slope of the operating line

Absorption: operating line lies ABOVE the equilibrium line (gas gives up
solute to liquid). Stripping: it lies BELOW.
```

The **minimum solvent rate** and column height come from how far the
operating line sits from the equilibrium line - the gap is the driving
force. Height is sized with the **HTU-NTU** method:

```text
Packed height:
  Z = HTU * NTU

  HTU = height of a transfer unit = G / (K_y . a . S)   [m]   (efficiency)
  NTU = number of transfer units  = integral of dy/(y - y*)  (difficulty)

For a dilute system with a straight, dilute-limit equilibrium line:
  NTU ~ ln[(y_in - y*)/(y_out - y*)]     more separation -> larger NTU
```

A quick solvent-rate check:

```python
# Absorb solute from gas: pick liquid rate above the minimum
G = 100.0            # mol/s gas (solute-free)
y_in, y_out = 0.02, 0.001      # mole fractions in and out
m = 0.8              # equilibrium slope y = m x, lean solvent x_in ~ 0
Lmin = G * (y_in - y_out) / (y_in / m - 0.0)   # simplest dilute estimate
L = 1.5 * Lmin       # operate at ~1.5x minimum (rule of thumb)
print(round(Lmin, 1), round(L, 1))   # design above Lmin for a finite column
```

```mermaid
graph TD
    GIN["Gas in solute rich"] --> COL["Packed column countercurrent"]
    LIN["Lean solvent in at top"] --> COL
    COL --> GOUT["Clean gas out at top"]
    COL --> LOUT["Loaded solvent out at bottom"]
    LOUT --> STRIP["Stripper regenerates solvent"]
    STRIP --> LIN
```

Remember: absorption moves solute gas-to-liquid, stripping reverses it; a
countercurrent packed column with an operating line of slope L/G does the
work, and height equals HTU times NTU.
