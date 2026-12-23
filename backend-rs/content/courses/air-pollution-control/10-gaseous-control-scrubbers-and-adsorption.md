# Gaseous control - scrubbers and adsorption

Removing *gaseous* pollutants (SO2, HCl, H2S, VOCs) is a mass-transfer
problem: move the molecule from the gas phase into a liquid or onto a
solid. Two approaches dominate.

**Absorption (wet scrubbing)** contacts the gas with a liquid that
dissolves or reacts with the pollutant. In a **packed tower**, gas rises
counter-current to a falling scrubbing liquid over packing that maximizes
contact area. For SO2, a **limestone or lime slurry** neutralizes the acid
gas - the basis of **flue-gas desulfurization (FGD)**:

```text
Wet FGD reaction (limestone):
  SO2 + CaCO3 + 1/2 O2 + 2 H2O  ->  CaSO4 . 2H2O + CO2
                                     (gypsum, a saleable byproduct)

Absorber sizing uses the transfer-unit concept:
  Height of packing Z = HTU * NTU
  HTU = height of a transfer unit (m)
  NTU = number of transfer units ~ ln(C_in / C_out) for dilute gas
```

The equilibrium that limits absorption is described by **Henry's law** -
the gas concentration a liquid can hold is proportional to its partial
pressure:

```text
  p_A = H * x_A
  p_A = partial pressure of solute in gas (atm)
  H   = Henry's law constant (atm per mole fraction)
  x_A = mole fraction in liquid
Low H (very soluble gas) makes absorption easy.
```

**Adsorption** binds molecules onto the surface of a solid - most often
**activated carbon** for VOCs and odors, or zeolites. It excels at low
concentrations and can recover solvent. The bed saturates over time,
tracked by a **breakthrough curve**; the spent carbon is then regenerated
(steam or thermal) or replaced.

```mermaid
graph LR
    GAS["Gas with SO2 or VOC"] --> ABS["Absorber packed tower"]
    ABS --> CLEAN["Cleaned gas"]
    ABS --> LIQ["Spent scrubbing liquid"]
    GAS --> ADS["Adsorber carbon bed"]
    ADS --> REGEN["Regenerate or replace carbon"]
```

Remember: absorption suits soluble or reactive gases at higher loads and
often makes a byproduct (gypsum); adsorption suits dilute VOCs and odors
and can recover the captured compound. Choose by solubility, concentration,
and whether you want recovery.
