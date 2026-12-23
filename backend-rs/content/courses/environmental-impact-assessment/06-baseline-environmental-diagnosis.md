# Baseline environmental diagnosis

The **baseline diagnosis** (in Brazil, the *diagnostico ambiental*) is the
"before" picture: a characterization of the environment as it is *without*
the project. Everything later depends on it - you cannot judge a change if
you never measured the starting point.

The diagnosis is organized into three interacting **environments**:

- **Physical environment** - climate, air quality, geology, soils, surface
  and groundwater, noise. Governed by standards like CONAMA 357/2005
  (water classes) and the WHO/EPA air-quality guidelines.
- **Biotic environment** - flora, fauna, ecosystems, protected areas,
  species of conservation concern, ecological corridors.
- **Socioeconomic environment** - population, land use, economy, culture,
  vulnerable groups, archaeological and heritage sites.

Two disciplines make a baseline credible:

- **Represent natural variability** - sample across at least one **wet and
  one dry season**, because a single measurement can badly mislead.
- **Distinguish trend from noise** - many indicators drift on their own;
  the baseline must capture that so later changes are attributed correctly.

A worked example - summarizing a water-quality parameter into a baseline
statistic and comparing it to the legal limit:

```python
import numpy as np

# Dissolved oxygen (mg/L), one sampling campaign, station R1
do_samples = np.array([7.8, 8.1, 6.9, 7.4, 8.0, 7.2, 6.7, 7.6])

baseline_mean = do_samples.mean()
p10 = np.percentile(do_samples, 10)      # a conservative low value
conama_class2_min = 5.0                   # CONAMA 357/2005, Class 2 river

print(round(baseline_mean, 2), round(p10, 2))   # 7.46  6.76
print("compliant" if p10 >= conama_class2_min else "breach")  # compliant
```

The baseline is not just numbers - it is also **maps and inventories**:
land-cover maps, species lists, a census of affected households. Remote
sensing and GIS increasingly supply the physical and land-use layers.

```mermaid
graph TD
    SITE["Study area"] --> PHYS["Physical environment"]
    SITE --> BIO["Biotic environment"]
    SITE --> SOCIO["Socioeconomic environment"]
    PHYS --> DATA["Sampling maps and inventories"]
    BIO --> DATA
    SOCIO --> DATA
    DATA --> REF["Reference condition without project"]
```

Remember: the baseline is the reference you measure every predicted impact
against - sample the natural variability, or your later comparisons are
meaningless.
