# Stabilization ponds

**Stabilization ponds (lagoas de estabilizacao)** are large, shallow
earthen basins that treat sewage using **natural processes** - sunlight,
algae, bacteria and long retention times - with almost no mechanical
equipment. They are cheap to build and run, tolerant of shock loads, and
excellent at removing pathogens, which makes them a great fit where land
is available and a warm climate drives the biology.

The common configurations, often in series:

- **Anaerobic pond** - deep (3 to 5 m), heavily loaded; settles solids
  and digests them anaerobically. Handles most of the BOD.
- **Facultative pond** - shallower (1.5 to 2 m); aerobic near the surface
  (algae release oxygen in sunlight) and anaerobic at the bottom. This
  **algae-bacteria symbiosis** is the heart of pond treatment.
- **Maturation pond** - shallow polishing pond whose job is **pathogen
  die-off** (sunlight, high pH, long retention) to meet coliform limits
  for reuse or discharge.

The design driver for a facultative pond is the **surface BOD loading
rate**, which depends on temperature:

```text
Design example - facultative pond area

Given:
  BOD load = 1,080 kg BOD/day = 1,080,000 g/day
  Surface loading (warm climate) Ls = 250 kg BOD per hectare per day
    = 25 g BOD per m2 per day

Required surface area:
  A = load / Ls = 1,080,000 g/day / 25 g per m2 per day
    = 43,200 m2 = 4.32 hectares

Check retention time at depth H = 1.8 m:
  V = A x H = 43,200 x 1.8 = 77,760 m3
  HRT = V / Q = 77,760 / 3,200 = about 24 days
```

```mermaid
graph LR
    IN["Raw sewage"] --> ANA["Anaerobic pond removes most BOD"]
    ANA --> FAC["Facultative pond algae and bacteria"]
    SUN["Sunlight drives algae oxygen"] --> FAC
    FAC --> MAT["Maturation pond kills pathogens"]
    MAT --> OUT["Effluent for reuse or discharge"]
```

Remember: ponds swap concrete and machines for land and time. The
algae-bacteria symbiosis in the facultative pond does the aerobic work,
and maturation ponds are the pathogen-removal champions.
