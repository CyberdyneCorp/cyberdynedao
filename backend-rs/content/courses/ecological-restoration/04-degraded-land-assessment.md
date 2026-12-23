# Degraded land assessment

Before you design anything, you diagnose the site. **Assessment**
establishes a **baseline** - the current physical, chemical and biological
condition - and compares it to a **reference** to define the restoration
gap and the limiting factors.

What to characterize:

- **Soil** - texture, pH, organic matter, bulk density (compaction),
  nutrients, salinity, and contaminants (heavy metals, hydrocarbons).
- **Hydrology** - water table, drainage, flooding regime; often the master
  variable, especially for wetlands.
- **Vegetation and seed bank** - remaining native cover, invasive species,
  whether a viable seed bank exists (natural regeneration is cheaper than
  planting when it works).
- **Landscape context** - nearby seed sources and habitat that will
  recolonize the site, and the surrounding land use.

The output is a set of **indicators** measured against reference values.
A useful, simple index compares each indicator to its reference and
averages:

```python
# Land Condition Index: 0 (degraded) .. 1 (equals reference)
def condition_index(site, reference):
    scores = []
    for key in reference:
        # cap each ratio at 1 so a site cannot "exceed" the reference
        ratio = min(site[key] / reference[key], 1.0)
        scores.append(ratio)
    return sum(scores) / len(scores)

reference = {"organic_matter_pct": 4.0, "cover_pct": 90, "species_n": 40}
site      = {"organic_matter_pct": 1.2, "cover_pct": 25, "species_n": 8}

print(round(condition_index(site, reference), 2))   # -> 0.28
```

An index near **0.28** flags a heavily degraded site: low organic matter,
sparse cover and few species - a large gap to close. Which indicator is
*worst* (here, cover and species) points to the limiting factors to
target first.

```mermaid
graph TD
    SITE["Degraded site"] --> SOIL["Soil texture pH organic matter"]
    SITE --> HYDRO["Hydrology and drainage"]
    SITE --> VEG["Vegetation and seed bank"]
    SOIL --> IND["Indicators vs reference"]
    HYDRO --> IND
    VEG --> IND
    IND --> GAP["Restoration gap and limiting factors"]
    GAP --> PLAN["Design targets the limiting factors"]
```

Remember: measure the baseline, compare to a reference, and let the
*worst-performing indicators* set your design priorities.
