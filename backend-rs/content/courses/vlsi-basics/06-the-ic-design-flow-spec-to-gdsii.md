# The IC design flow: spec to GDSII

A chip travels a long pipeline from idea to silicon. Knowing the stages tells you
where your RTL fits and what each tool does.

```mermaid
flowchart LR
  SPEC["spec / architecture"] --> RTL["RTL (SystemVerilog)"]
  RTL --> SYN["logic synthesis -> gate netlist"]
  SYN --> PNR["place & route"]
  PNR --> SIGN["timing/power signoff"]
  SIGN --> GDS["GDSII -> mask / fab"]
```

## The stages

1. **Specification & architecture** - what the chip does, performance, power,
   area budgets.
2. **RTL design** - describe behavior register-transfer-level in
   **SystemVerilog** or VHDL; verify with simulation and testbenches.
3. **Logic synthesis** - a tool maps RTL to a **gate-level netlist** of
   standard cells, optimizing for timing/area/power.
4. **Place & route (P&R)** - physically place cells and wire them together on
   the silicon floorplan.
5. **Signoff** - static timing analysis, power, and physical verification
   confirm the design meets constraints.
6. **GDSII** - the final layout file sent to the **foundry** to make the masks.

## ASIC vs FPGA

| | ASIC | FPGA |
|--|------|------|
| What it is | custom silicon, fixed at fab | pre-fabricated, **reconfigurable** logic |
| NRE / unit cost | huge NRE, tiny unit cost | no NRE, higher unit cost |
| Performance / power | best | good, but more overhead |
| Time to working chip | months | minutes (just reprogram) |
| Best for | very high volume, max performance | prototypes, low/medium volume, field updates |

The **same RTL** can target either: synthesis maps to standard cells (ASIC) or
to look-up tables and the FPGA fabric. ASICs power iPhones and data-center
accelerators; FPGAs power prototypes, networking gear, and aerospace where a
field update beats a respin.

## A simple comparison

The relative *unit* cost of each technology crosses over with volume: FPGAs win
at low volume, ASICs win once the NRE is amortized.

```plot
{"title": "Cost per part vs production volume (relative)", "xLabel": "volume (thousands of units)", "yLabel": "cost per part (relative)", "xRange": [1, 100], "yRange": [0, 60], "grid": true, "functions": [{"expr": "30000/x + 2", "label": "ASIC (huge NRE, cheap parts)", "color": "#2563eb"}, {"expr": "0*x + 25", "label": "FPGA (no NRE, pricey parts)", "color": "#dc2626"}]}
```

The crossover (where the lines meet) is the volume above which an ASIC pays off.

```systemverilog
// The same module targets an ASIC standard-cell library or an FPGA fabric.
module adder8 (input  logic [7:0] a, b,
               output logic [8:0] sum);
  assign sum = a + b;
endmodule
```

```python
def adder8(a: int, b: int) -> int:
    return (a & 0xFF) + (b & 0xFF)  # the model synthesis must match
```

**Next:** what the layout actually looks like, and the rules it must obey.
