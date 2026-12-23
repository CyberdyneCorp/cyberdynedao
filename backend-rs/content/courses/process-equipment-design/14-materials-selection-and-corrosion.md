# Materials selection and corrosion

A vessel sized perfectly to code still fails early if it is built from the
wrong metal for the fluid it holds. **Materials selection** picks a
material of construction that is strong enough, resists the specific
**corrosion** of the service, and is affordable - and it drives the
**corrosion allowance** the mechanical design carries.

The common workhorses, cheapest first:

- **Carbon steel** (e.g. SA-516-70) - cheap, strong, the default for
  non-corrosive service; corrodes in wet or acidic conditions, so it
  carries a corrosion allowance.
- **Stainless steels** - **304/304L** and **316/316L** resist many
  corrosive services by forming a passive chromium-oxide film; 316 adds
  molybdenum for chloride and acid resistance.
- **Nickel alloys** (Hastelloy, Inconel), **titanium**, and non-metals
  (**lined** vessels, glass-lined, FRP) - for aggressive acids, chlorides
  or high temperature, at rising cost.

Corrosion is not one thing - the **mechanism** decides the right material:

- **Uniform corrosion** - even thinning; handled with a corrosion
  allowance and a known **corrosion rate** (often quoted in mm/year or
  mils/year).
- **Pitting and crevice corrosion** - localized attack, often by
  **chlorides**, that perforates while most of the wall looks fine.
- **Stress-corrosion cracking (SCC)** - cracking under the combination of
  tensile stress and a specific environment (e.g. chloride SCC of
  austenitic stainless, caustic or sulfide SCC).
- **Galvanic corrosion** - two dissimilar metals in contact in an
  electrolyte; the less noble one corrodes faster.

Selecting a material and sizing its allowance:

```text
Corrosion allowance from rate and life:

    CA = corrosion_rate * design_life

Worked example:
  Carbon steel, measured rate = 0.15 mm/year, design life = 20 years
    CA = 0.15 * 20 = 3.0 mm   -> add 3 mm to the pressure thickness

  If the rate were 0.5 mm/year, CA = 10 mm - at that point a more
  corrosion-resistant alloy or a lining is usually cheaper over the life
  than carrying 10 mm of sacrificial carbon steel.
```

Tools like a **corrosion (materials selection) chart** and standards such
as **NACE/AMPP** guidance (for example for sour, sulfide-containing
service) turn service conditions into an allowable material list.

```mermaid
graph TD
    SERVICE["Fluid temperature and contaminants"] --> MECH{"Corrosion mechanism"}
    MECH -->|"uniform"| CA["Carbon steel plus corrosion allowance"]
    MECH -->|"chlorides pitting or SCC"| ALLOY["316L or higher alloy"]
    MECH -->|"aggressive acid"| EXOTIC["Nickel alloy titanium or lining"]
    CA --> LIFE["Allowance equals rate times life"]
    ALLOY --> COST["Balance material cost against life"]
    EXOTIC --> COST
```

Remember: identify the corrosion *mechanism* first, pick a material that
resists it, and let the corrosion rate and design life set the allowance -
switching to a better alloy is often cheaper than carrying thick
sacrificial metal.
