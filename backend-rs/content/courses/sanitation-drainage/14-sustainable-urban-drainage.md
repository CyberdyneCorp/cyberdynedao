# Sustainable urban drainage

Traditional drainage tries to move stormwater **away as fast as possible** -
which just pushes the flood downstream and makes it worse for everyone below.
The modern paradigm inverts that goal: **hold the water where it falls, slow
it down, and let it soak in.** The same idea has several names:

- **SUDS** - Sustainable Urban Drainage Systems (UK).
- **LID** - Low Impact Development (USA).
- **BMPs** - Best Management Practices; **Sponge City** (China).

The unifying principle is to **mimic the pre-development hydrology**: restore
infiltration, evapotranspiration, and storage that paving removed, so the
catchment behaves more like it did before it was built on. Common measures:

- **Permeable pavements** - porous asphalt, pervious concrete, or block pavers
  that let rain infiltrate through the surface into a stone reservoir below,
  instead of running off.
- **Bioretention and rain gardens** - shallow planted depressions that pond,
  filter, and infiltrate runoff.
- **Green roofs** - soil and vegetation that store and evapotranspire rain.
- **Infiltration trenches and soakaways**, **swales** (grassed channels), and
  **detention/retention basins** that store the peak and release it slowly.

Besides cutting the peak flow, these measures **treat** the water (removing
sediment and pollutants), recharge groundwater, and cool and green the city.

```mermaid
graph TD
    RAIN["Rainfall on the lot"] --> GREEN["Green roof stores and evaporates"]
    RAIN --> PERM["Permeable pavement infiltrates"]
    GREEN --> RG["Rain garden bioretention"]
    PERM --> RES["Stone reservoir stores"]
    RG --> INF["Infiltration to groundwater"]
    RES --> INF
    RG --> SLOW["Slow release to drainage"]
```

**Worked example - sizing a permeable-pavement reservoir.** A 500 m2 permeable
lot must capture a design rainfall depth of 40 mm without overflowing. The
sub-base stone has a void ratio (porosity) of 30%.

```text
Volume of rain to store:
  V.rain = area * depth = 500 m2 * 0.040 m = 20 m3

Storage available per metre of stone depth:
  usable = porosity = 0.30, so 1 m of stone over 500 m2 holds
  500 * 1 * 0.30 = 150 m3 per metre of depth.

Required stone-reservoir depth:
  d = V.rain / (area * porosity)
    = 20 / (500 * 0.30)
    = 20 / 150
    = 0.133 m  ->  about 0.15 m of stone sub-base (rounded up).
```

Remember: sustainable drainage manages the storm **at source** - infiltrate,
detain, and slowly release - so the city sheds less water, and cleaner water,
than a pipe-everything-away approach.
