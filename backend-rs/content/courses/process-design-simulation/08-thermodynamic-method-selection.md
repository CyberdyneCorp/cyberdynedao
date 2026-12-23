# Thermodynamic method selection

The single most consequential choice in a simulation is the
**thermodynamic property method** (also called the property package or
fluid package). It sets how the simulator computes **phase equilibrium**
(the K-values that decide what boils and what dissolves) and enthalpies.
Pick it wrong and every downstream result - column, recycle, duty - is
wrong, even though the solver still "converges."

There are two broad families:

- **Equation-of-state (EOS)** methods - **Peng-Robinson (PR)** and
  **Soave-Redlich-Kwong (SRK)**. They handle both vapor and liquid from
  one equation and shine for **non-polar and lightly polar** systems at
  high pressure: hydrocarbons, natural gas, refinery streams, light gases.
- **Activity-coefficient** methods - **NRTL**, **UNIQUAC**, **Wilson**.
  They model **strongly non-ideal liquids** - polar mixtures, alcohols,
  water, anything that might form an **azeotrope** or split into two
  liquid phases - at low to moderate pressure. The vapor is handled
  separately (ideal gas or an EOS).

A widely used **selection heuristic**:

```text
Is the system real (non-ideal) polar liquid? e.g. water, alcohols, acids
  YES -> activity-coefficient model
          moderate/low pressure   -> NRTL or UNIQUAC (Wilson if no LLE)
          need vapor at pressure  -> pair with an EOS for the vapor
  NO (non-polar, hydrocarbons, gases, high pressure)
      -> equation of state: Peng-Robinson or SRK
Electrolytes / acids-bases in water -> electrolyte NRTL
Always: check binary interaction parameters exist and are regressed to
data; a missing or estimated parameter is the usual reason a column is wrong.
```

The parameters matter as much as the model: NRTL and UNIQUAC rely on
**binary interaction parameters** regressed against experimental VLE/LLE
data. If those are missing, the simulator estimates them (e.g. UNIFAC
group contribution) - useful for screening, dangerous for final design.

```mermaid
graph TD
    START["Choose property method"] --> Q1{"Polar non-ideal liquid?"}
    Q1 -->|"yes"| ACT["Activity model NRTL or UNIQUAC"]
    Q1 -->|"no"| EOS["Equation of state PR or SRK"]
    ACT --> Q2{"Electrolytes present?"}
    Q2 -->|"yes"| ELEC["Electrolyte NRTL"]
    Q2 -->|"no"| PARAMS["Check binary parameters vs data"]
    EOS --> PARAMS
    PARAMS --> DONE["Validate against known data"]
```

Remember: EOS (Peng-Robinson, SRK) for non-polar and high pressure;
activity models (NRTL, UNIQUAC, Wilson) for polar, non-ideal liquids and
azeotropes - and always validate the binary parameters against real data.
