# Water and burn indices (NDWI, NBR)

The same normalized-difference recipe maps water and fire, just with
different bands chosen for what those surfaces do to light.

**Water** reflects green but strongly absorbs near-infrared and shortwave
infrared. There are two common "NDWI" indices - watch which one you mean:

```text
McFeeters NDWI (open water):   (Green - NIR)  / (Green + NIR)
Gao NDWI / NDMI (leaf moisture): (NIR - SWIR)  / (NIR + SWIR)

Open water: McFeeters NDWI > 0
Sentinel-2: Green = B3, NIR = B8, SWIR = B11
```

McFeeters NDWI is for delineating **open water bodies**; the Gao version
(often called NDMI) tracks **vegetation and soil moisture**. Naming the
one you use avoids a classic mix-up.

**Burn severity** uses the strong contrast between NIR (high in healthy
vegetation) and SWIR (high in charred, dry ground). The **NBR**,
Normalized Burn Ratio:

```text
NBR = (NIR - SWIR) / (NIR + SWIR)
Sentinel-2: NIR = B8, SWIR = B12

Burn severity from before/after a fire:
dNBR = NBR_prefire - NBR_postfire
  dNBR > 0.66   high severity
  0.27 to 0.66  moderate severity
  0.10 to 0.27  low severity
  < 0.10        unburned
```

The key move for fire is **dNBR** - the difference of NBR between a
pre-fire and post-fire image - which is a change-detection index (the
subject of a later lesson) tuned for burns.

```mermaid
graph TD
    IMG["Reflectance bands"] --> WQ{"Mapping water or fire"}
    WQ -->|"water"| NDWI["McFeeters NDWI Green and NIR"]
    WQ -->|"moisture"| NDMI["Gao NDWI NIR and SWIR"]
    WQ -->|"fire"| NBR["NBR NIR and SWIR"]
    NBR --> DNBR["dNBR prefire minus postfire"]
    DNBR --> SEV["Burn severity classes"]
```

Remember: pick the bands for the physics - green vs NIR for open water,
NIR vs SWIR for moisture and burns - and use the before/after difference
(dNBR) to grade fire severity.
