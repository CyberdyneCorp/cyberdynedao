# Memory design: SRAM, DRAM, ROM & sense amplifiers

Most of a modern chip's *transistors* are **memory**. Memory is laid out as dense
**arrays** of identical cells addressed by rows (word lines) and columns (bit
lines), and the cell design dominates density, speed, and power.

## The 6T SRAM cell

Static RAM stores one bit in **cross-coupled inverters** (a latch) plus two
access transistors - **six transistors** total:

```mermaid
flowchart LR
  WL["word line"] --> AL["access L"]
  WL --> AR["access R"]
  AL --> Q(("Q"))
  AR --> QB(("Q-bar"))
  Q --> INV1["inverter"] --> QB
  QB --> INV2["inverter"] --> Q
```

- **Read/write** by driving the word line and the two **bit lines** (BL, BL-bar).
- It is **static**: holds its value as long as power is on, no refresh.
- Fast and robust, but **6 transistors per bit** makes it area-hungry - which is
  why caches (L1/L2/L3) are SRAM and are a huge fraction of a CPU's die area.

Sizing the cell is a careful balance of **read stability** (don't flip the bit
while reading) against **writeability** (be able to flip it on a write) against
area - the SRAM "butterfly" margins.

## DRAM

Dynamic RAM stores a bit as charge on a tiny capacitor with **one transistor**
(1T1C) - far denser, which is why main memory is DRAM. But the charge **leaks**,
so DRAM must be **refreshed** every few milliseconds, and reads are
**destructive** (you must write the value back).

## ROM

Read-only memory bakes its contents into the layout (presence/absence of a
transistor at each cross-point) - dense and nonvolatile, used for boot code and
constants. Flash/EEPROM add reprogrammability.

## Sense amplifiers

Bit lines are long and heavily loaded, so a read only nudges them by a tiny
**$\Delta V$**. A **sense amplifier** is a fast differential comparator that
amplifies that small difference into a full logic level quickly. The bigger the
swing you wait for, the slower the read - sense amps let you decide early. Slide
the sensing threshold and see how a smaller required swing speeds the read:

```plot
{"title": "Bit-line develops a small delta-V; sense amp decides early", "xLabel": "time (ns)", "yLabel": "bit-line difference (mV)", "xRange": [0, 3], "yRange": [0, 220], "grid": true, "controls": [{"name": "thresh", "range": [20, 200], "value": 100, "label": "sense threshold (mV)"}], "functions": [{"expr": "200*(1 - exp(-x/0.8))", "label": "delta-V(t)"}, {"expr": "0*x + thresh", "label": "sense threshold", "color": "#dc2626"}]}
```

```systemverilog
// Inferred memory: synthesis maps this to a RAM macro or flops.
module ram16x8 (input logic clk, we, input logic [3:0] addr,
                input logic [7:0] din, output logic [7:0] dout);
  logic [7:0] mem [0:15];
  always_ff @(posedge clk) begin
    if (we) mem[addr] <= din;
    dout <= mem[addr];
  end
endmodule
```

```python
def sense_time(target_mv: float, tau_ns: float = 0.8, swing_mv: float = 200.0) -> float:
    import math
    # time for the bit-line difference to reach the sense threshold
    return -tau_ns * math.log(1.0 - target_mv / swing_mv)
```

> **Practical insight:** memory is a separate craft from logic. You usually
> **instantiate vendor memory macros** (compiled SRAM, DRAM controllers) rather
> than draw cells, but knowing 6T vs 1T1C explains the cache-vs-DRAM hierarchy in
> every computer.

**Next:** put delay and power together in code.
