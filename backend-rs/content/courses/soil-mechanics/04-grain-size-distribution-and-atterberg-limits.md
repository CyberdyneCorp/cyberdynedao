# Grain-size distribution and Atterberg limits

Two families of tests describe a soil's grains: **grain-size
distribution** for the coarse fraction and the **Atterberg limits** for
the fine (clay and silt) fraction.

**Grain-size distribution** is found by **sieving** the coarse grains and,
for particles finer than the No. 200 sieve (0.075 mm), by
**sedimentation** (hydrometer). The result is a curve of percent passing
against grain diameter on a log scale. From it we read characteristic
diameters and two shape coefficients:

```text
D10 = diameter at 10 percent passing  (the "effective size")
D30 = diameter at 30 percent passing
D60 = diameter at 60 percent passing

Coefficient of uniformity   Cu = D60 / D10
Coefficient of curvature     Cc = (D30)^2 / (D10 * D60)

Well graded gravel: Cu > 4  and  1 <= Cc <= 3
Well graded sand:   Cu > 6  and  1 <= Cc <= 3
A high Cu means a wide range of sizes (well graded);
Cu near 1 means one size dominates (poorly graded, uniform).
```

The **Atterberg limits** capture how fine-grained soil changes state with
water content. As water is added, a clay passes solid -> semisolid ->
plastic -> liquid. The boundaries are:

- **Shrinkage limit (SL)** - below it, drying no longer shrinks the soil.
- **Plastic limit (PL)** - the water content where the soil starts to
  crumble when rolled into a 3 mm thread.
- **Liquid limit (LL)** - the water content at which it begins to flow
  (Casagrande cup or fall cone).

The single most useful derived number is the **plasticity index**:

```text
Plasticity Index   PI = LL - PL
Liquidity Index    LI = (w - PL) / PI

Worked example:  LL = 52,  PL = 24,  in-situ w = 31
PI = 52 - 24 = 28   (a highly plastic clay, CH)
LI = (31 - 24) / 28 = 0.25   (stiff, closer to the plastic limit)
```

```mermaid
graph LR
    SOIL["Soil sample"] --> COARSE["Coarse fraction"]
    SOIL --> FINE["Fine fraction"]
    COARSE --> SIEVE["Sieve analysis Cu and Cc"]
    FINE --> ATT["Atterberg limits"]
    ATT --> LL["Liquid limit"]
    ATT --> PL["Plastic limit"]
    LL --> PI["Plasticity index PI equals LL minus PL"]
    PL --> PI
```

Remember: sieve/hydrometer describe the *grains*; Atterberg limits describe
how the *fines* behave with water. Together they feed the classification.
