# Layout & design rules

Eventually transistors and wires become **geometry**: stacked rectangles on
different material **layers**. Layout is where logical intent meets manufacturing
reality.

## The layers

From bottom up, roughly:

- **Active / diffusion** - where transistors live (source/drain regions).
- **Polysilicon** - the gate; where poly crosses active, a transistor forms.
- **Contacts / vias** - vertical connections between layers.
- **Metal 1, Metal 2, ... (M1-M10+)** - the wiring stack that routes signals,
  power, and clock.

```mermaid
flowchart TB
  M2["Metal 2 (routing)"] --> V1["via"]
  V1 --> M1["Metal 1 (routing)"]
  M1 --> CT["contact"]
  CT --> POLY["poly gate over active"]
  POLY --> ACT["active / diffusion (transistor)"]
```

## Lambda rules and stick diagrams

To stay process-portable, classic layouts use **lambda ($\lambda$) rules**:
express every spacing and width as a multiple of one scalable unit $\lambda$
(half the minimum feature size). A minimum wire might be $3\lambda$ wide with
$3\lambda$ spacing.

A **stick diagram** is a quick, color-coded sketch of a cell - lines for poly and
metal, without exact dimensions - used to plan a layout's topology before drawing
real rectangles.

## DRC and LVS - the two gatekeepers

- **DRC (Design Rule Check)** - verifies the geometry obeys the foundry's rules
  (minimum widths, spacings, enclosures). A DRC-clean layout is *manufacturable*.
- **LVS (Layout Versus Schematic)** - extracts a netlist from the drawn layout
  and checks it **matches the schematic/netlist** you intended. LVS-clean means
  *you drew what you meant*.

You are not done until both pass.

## Area scales with the square of the rule

If you tighten the design rule (feature size) by a factor $k$, the area of a
fixed-function block scales roughly as $1/k^2$ - the engine of Moore's Law. Slide
the feature size and watch a cell's relative area:

```plot
{"title": "Cell area vs feature size (area ~ 1/feature^2)", "xLabel": "feature size (relative)", "yLabel": "cell area (relative)", "xRange": [0.2, 2], "yRange": [0, 30], "grid": true, "controls": [{"name": "cells", "range": [1, 4], "value": 1, "label": "number of cells"}], "functions": [{"expr": "cells*1/(x*x)", "label": "area"}]}
```

```systemverilog
// RTL is layer-agnostic, but constraints tell P&R the physical targets.
// (constraint excerpt, not synthesizable logic)
//   create_clock -period 2.0 [get_ports clk]
//   set_max_area 5000
module cell_top (input logic clk, a, output logic y);
  always_ff @(posedge clk) y <= ~a;
endmodule
```

```python
def cell_area(feature_um: float, base_area_um2: float = 4.0) -> float:
    # smaller feature -> quadratically smaller area for the same function
    return base_area_um2 * feature_um**2
```

> **Practical insight:** designers almost never draw transistor rectangles
> today - they use **standard cells** that are already DRC/LVS-clean. But
> understanding layers and rules explains *why* wires have delay, why density is
> limited, and why DRC/LVS failures block tape-out.

**Next:** make the inverter VTC and noise margins concrete in code.
