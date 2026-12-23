
# Machining: turning, milling, drilling

Machining removes material with a hard cutting tool to reach tight tolerances and
fine finishes that casting and forming cannot. The three workhorses are
**turning** (rotating workpiece, single-point tool), **milling** (rotating
multi-tooth cutter, stationary work) and **drilling** (rotating drill makes
holes).

The key kinematic variable is **cutting speed** $v_c$, the surface speed at the
cut. For turning a diameter $D$ at spindle speed $N$:

$$v_c = \pi D N$$

Material is removed at the **material removal rate (MRR)**. In turning,
$\mathrm{MRR} = v_c\, f\, d$, where $f$ is the feed and $d$ the depth of cut.
Higher MRR means faster production but more heat and faster tool wear.

```mermaid
flowchart LR
  W[Workpiece] --> T[Turning: round parts]
  W --> M[Milling: flats, slots, pockets]
  W --> D[Drilling: holes]
  T --> S[Surface finish + tolerance]
  M --> S
  D --> S
```

Most cutting energy becomes heat at the tool-chip interface, so coolant and the
right tool material (HSS, carbide, ceramic, CBN) matter. Surface finish improves
with smaller feed and larger tool nose radius; roughly $R_a \approx f^2/(32 r)$.

**Next:** putting parts together by joining.
