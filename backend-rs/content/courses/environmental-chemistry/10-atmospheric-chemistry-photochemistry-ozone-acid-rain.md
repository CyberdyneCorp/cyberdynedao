# Atmospheric chemistry - photochemistry, ozone, acid rain

The atmosphere is a **photochemical reactor** driven by sunlight. The same
molecule, ozone, is protective high up and harmful at ground level - a
distinction worth getting straight.

**Stratospheric ozone** (the "good" ozone layer) forms and shields us from
ultraviolet light through the Chapman cycle:

```text
O2  +  UV  ->  O  +  O            (photolysis of oxygen)
O   +  O2  ->  O3                 (ozone formation)
O3  +  UV  ->  O2  +  O           (ozone absorbs UV - the shield)

Catalytic destruction by chlorine (from CFCs):
  Cl   +  O3  ->  ClO  +  O2
  ClO  +  O   ->  Cl   +  O2       (Cl regenerated - one atom kills many O3)
```

Because chlorine is regenerated, one CFC-derived chlorine atom can destroy
thousands of ozone molecules - the mechanism behind the ozone hole and the
reason the **Montreal Protocol** phased CFCs out.

**Tropospheric (ground-level) ozone** is the "bad" ozone - a component of
**photochemical smog**. It is not emitted directly; it forms when sunlight
drives reactions between nitrogen oxides (NOx) and volatile organic
compounds (VOCs) from traffic and industry:

```text
NO2  +  UV  ->  NO  +  O
O    +  O2  ->  O3               (ozone builds up in sunlit, VOC-rich air)
```

**Acid rain** is the third classic atmospheric problem. Sulfur and
nitrogen oxides from fossil-fuel combustion oxidise and dissolve in cloud
water:

```text
SO2  +  oxidation  +  H2O  ->  H2SO4   (sulfuric acid)
NOx  +  oxidation  +  H2O  ->  HNO3    (nitric acid)

Clean rain is naturally about pH 5.6 (from dissolved CO2);
acid rain drops well below - pH 4 has been recorded downwind of
coal regions, acidifying lakes and stripping nutrients from soil.
```

```mermaid
graph TD
    SUN["Sunlight UV"] --> STRAT["Stratosphere ozone shield"]
    CFC["CFC chlorine"] --> DESTROY["Catalytic ozone loss"]
    STRAT --> DESTROY
    SUN --> SMOG["Ground level ozone and smog"]
    NOX["NOx and VOCs from traffic"] --> SMOG
    SO2["SO2 and NOx from combustion"] --> ACID["Acid rain sulfuric and nitric"]
    ACID --> LAKES["Acidified lakes and soils"]
```

Remember: ozone is good in the stratosphere (a UV shield destroyed
catalytically by CFCs) and bad at ground level (smog from NOx and VOCs);
acid rain comes from SO2 and NOx oxidising to strong acids. AERMOD and
similar models translate these emissions into ground-level concentrations.
