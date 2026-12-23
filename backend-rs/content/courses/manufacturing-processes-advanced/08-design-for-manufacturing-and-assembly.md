
# Design for manufacturing and assembly

**Design for Manufacturing and Assembly (DFMA)** moves cost decisions upstream:
70-80% of a product's cost is locked in at design. The principles are simple but
powerful — minimise part count, design for the chosen process, use standard
features and fasteners, and ease assembly (symmetry, self-location, top-down
insertion).

The **Boothroyd-Dewhurst** method scores a design's assembly efficiency:

$$\eta_{\text{assy}} = \frac{N_{\min}\,t_a}{T_{\text{assy}}}$$

where $N_{\min}$ is the theoretical minimum number of parts (a part must move
relative to its neighbours, be of different material, or need separation for
assembly — otherwise combine it), $t_a$ an ideal handling+insertion time, and
$T_{\text{assy}}$ the actual time. Low efficiency flags parts to merge.

```mermaid
flowchart TB
  S[Design intent] --> Q1{Must it move<br/>relative to others?}
  Q1 -- no --> Q2{Different material<br/>required?}
  Q1 -- yes --> K[Keep as separate part]
  Q2 -- no --> Q3{Needed for<br/>assembly/service?}
  Q2 -- yes --> K
  Q3 -- no --> C[Candidate to combine]
  Q3 -- yes --> K
```

```python
# Boothroyd-Dewhurst assembly efficiency
N_min = 4          # theoretical minimum parts
t_a = 3.0          # ideal time per part (s)
T_assy = 38.0      # actual total assembly time (s)
eta = N_min * t_a / T_assy
print(f"Design efficiency = {eta*100:.0f}%  (>60% is good; redesign if low)")
```

Coupled with **GD&T** (ISO 1101 / ASME Y14.5) to communicate functional
tolerances and tolerance stack-up analysis, DFMA turns process knowledge into
designs that are cheaper, faster and more reliable to make.

**Next:** test what you've learned.
