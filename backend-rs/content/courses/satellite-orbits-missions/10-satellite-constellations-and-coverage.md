# Satellite constellations and coverage

A single LEO satellite revisits a given place only every few days. When a
mission needs **frequent global coverage**, the answer is a
**constellation** - multiple satellites sharing the workload, arranged so
their ground tracks interleave and their revisit time drops.

Key ideas:

- **Swath width** - the strip of ground an instrument images on each pass.
  Wider swaths tile the globe with fewer orbits, at the cost of resolution.
- **Revisit time** - how often any point is re-imaged. Adding satellites
  in the same orbit plane, or phasing them across several planes, cuts
  revisit roughly in proportion to the number of satellites.
- **Phasing** - spacing satellites evenly (in mean anomaly within a plane,
  and in RAAN across planes) so coverage gaps are filled rather than
  duplicated. A **Walker constellation** parameterizes this as
  total/planes/phasing.

The revisit improvement is close to linear in satellite count:

```text
revisit_constellation ~ revisit_single / N   (for N well-phased satellites)

  Sentinel-2 single satellite repeat = 10 days
  Two satellites (2A + 2B), phased 180 deg apart in the same plane:
    effective revisit at the equator = 10 / 2 = 5 days
    (better at higher latitudes, where tracks overlap)

  Large commercial constellations (100+ small satellites) push
  revisit to daily or even sub-daily.
```

Constellations changed the economics of EO: instead of one large, costly
satellite, many small ones give **temporal density** - the ability to see
change as it happens, which is what most modern monitoring (agriculture,
disasters, security) actually needs.

```mermaid
graph LR
    ONE["Single satellite"] --> SLOW["Revisit every few days"]
    SLOW --> ADD["Add satellites and planes"]
    ADD --> PHASE["Phase them evenly Walker"]
    PHASE --> INTER["Ground tracks interleave"]
    INTER --> FAST["Daily or sub daily revisit"]
    FAST --> TEMPORAL["High temporal density"]
```

Remember: one satellite gives resolution; a well-phased constellation
gives revisit - and modern monitoring is mostly about revisit.
