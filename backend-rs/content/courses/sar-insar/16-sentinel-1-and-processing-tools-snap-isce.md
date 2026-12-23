# Sentinel-1 and processing tools (SNAP, ISCE)

The workhorse of open InSAR is **Sentinel-1**, the Copernicus C-band
radar mission. Its free, systematic global coverage on a short repeat
cycle made routine InSAR possible for everyone.

Key facts to know:

- **C-band**, ~5.6 cm wavelength; **sun-synchronous** orbit.
- Main land mode is **Interferometric Wide (IW)** swath, ~250 km wide,
  acquired with **TOPS** (Terrain Observation by Progressive Scans).
- **Revisit** ~12 days per satellite (6 days when two satellites fly).
- Products: **SLC** (complex, for InSAR) and **GRD** (detected amplitude,
  geocoded-friendly, for backscatter work).

TOPS mode steers the beam in azimuth, which demands **very precise
co-registration** (better than ~1/1000 of a pixel) and an extra
**Enhanced Spectral Diversity (ESD)** step to align bursts - a detail
every Sentinel-1 InSAR workflow handles.

Two open toolchains dominate:

- **SNAP** (ESA Sentinel Application Platform) - GUI plus the `gpt`
  command-line graph processor. Friendly for standard IW interferograms.
- **ISCE2 / ISCE3** (JPL) and **MintPy** - scriptable, research-grade,
  strong for full time-series (SBAS/PS) processing; ISCE also underpins
  NISAR.

A minimal SNAP `gpt` interferogram workflow (each step is a graph
operator):

```text
Read master and slave SLC
  -> TOPSAR-Split (pick sub-swath and bursts)
  -> Apply-Orbit-File (precise orbits)
  -> Back-Geocoding + Enhanced-Spectral-Diversity (co-register)
  -> Interferogram (form complex product, estimate coherence)
  -> TOPSAR-Deburst
  -> TopoPhaseRemoval (subtract DEM/flat-Earth phase)
  -> GoldsteinPhaseFiltering (reduce phase noise)
  -> export to SNAPHU for unwrapping
  -> Phase-to-Displacement or Phase-to-Elevation
  -> Terrain-Correction (geocode to WGS84 / UTM GeoTIFF)
```

The final **Range-Doppler terrain correction** step warps the result from
radar (slant-range/azimuth) coordinates into a map projection (e.g.
EPSG:4326 or a UTM zone) so it overlays a GIS. **SNAPHU** does the phase
unwrapping in both toolchains.

```mermaid
graph LR
    S1["Sentinel-1 SLC pair"] --> COREG["Co-register and ESD"]
    COREG --> IFG["Form interferogram"]
    IFG --> FILT["Goldstein filter"]
    FILT --> UNW["SNAPHU unwrapping"]
    UNW --> DISP["Phase to displacement or height"]
    DISP --> GEO["Terrain correction to map CRS"]
```

Remember: Sentinel-1 (C-band, IW/TOPS, SLC) plus SNAP or ISCE/MintPy is
the standard open path - co-register precisely, form and filter the
interferogram, unwrap with SNAPHU, convert to motion or height, and
geocode to a real CRS.
