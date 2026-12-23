# Recycling and material recovery

**Recycling** returns discarded materials to production as feedstock,
saving raw resources and landfill space. It sits high in the **waste
hierarchy** (reduce, reuse, recycle, recover energy, dispose), and in
Brazil it is a legal duty under the PNRS and organised largely through
**selective collection** (coleta seletiva) and cooperatives of waste
pickers (catadores).

Two collection models feed recovery:

- **Source separation** - generators split recyclables (dry) from organics
  and rejects (wet). Cleaner streams, higher-value output.
- **Mixed collection with a MRF** - a **Materials Recovery Facility** sorts
  a commingled stream mechanically and manually.

Inside a MRF the stream is separated by physical property:

- **Trommel screen** - separates by size.
- **Magnetic separator** - pulls out ferrous metals.
- **Eddy-current separator** - repels non-ferrous metals (aluminium).
- **Optical sorters** - identify plastics by resin type (PET, HDPE...).
- **Manual picking** - final quality control.

The key performance number is the **recovery rate** - how much of the
material actually entering recovery comes out as usable product, versus
lost to residue and contamination:

```python
# Recovery efficiency through a MRF line
recyclables_in = 34_000      # kg of plastic delivered to the MRF
recovered = 27_200           # kg baled as clean product
residue = recyclables_in - recovered

recovery_rate = recovered / recyclables_in * 100
print(f"Recovery rate: {recovery_rate:.1f} percent")   # 80.0 percent
print(f"Residue to landfill: {residue} kg")            # 6800 kg

# Diversion rate for the whole city
msw_total = 270_000          # kg/day
diverted = 95_000            # kg/day recycled + composted
print(f"Diversion: {diverted / msw_total * 100:.1f} percent")  # 35.2 percent
```

```mermaid
graph LR
    IN["Commingled recyclables"] --> TROMMEL["Trommel size screen"]
    TROMMEL --> MAGNET["Magnet ferrous metal"]
    MAGNET --> EDDY["Eddy current aluminium"]
    EDDY --> OPTICAL["Optical plastic sorting"]
    OPTICAL --> PICK["Manual quality picking"]
    PICK --> BALE["Baled product to market"]
```

Remember: recycling only counts what is **recovered clean and sold**.
Contamination is the enemy - a load of recyclables spoiled by food waste
can end up in the landfill anyway, which is why source separation matters.
