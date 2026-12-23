# FPGA primitives & resources: block RAM, DSP & clocks

A modern FPGA is not *only* LUTs and flip-flops. The vendors hardened the most
common, area-hungry functions into **dedicated silicon blocks** scattered across
the fabric. Using them is far smaller and faster than building the same thing
out of LUTs.

## The resource menu

| Primitive | What it is | Use it for |
|-----------|------------|------------|
| **Block RAM (BRAM)** | dedicated dual-port SRAM (e.g. 18/36 kbit each) | buffers, FIFOs, lookup tables, small caches |
| **DSP slice** | a hardened multiply-accumulate (e.g. 18x18 -> add) | filters, FFTs, matrix multiply, ML |
| **Distributed RAM** | LUTs reused as tiny RAM | very small memories |
| **Clock resources** | dedicated low-skew clock trees, **PLL/MMCM** | generate and distribute clocks |
| **I/O banks** | configurable pins (LVCMOS, LVDS, ...) | talk to the outside world |
| **Transceivers** | multi-gigabit serial (GTX/GTY) | PCIe, Ethernet, SerDes |

## Why DSP slices matter: multiplies are expensive in LUTs

An $N$-bit multiply built from LUTs costs on the order of $N^2$ logic, but a DSP
slice does an 18x18 (or wider) multiply in **one** hardened block. Compare the LUT
cost of LUT-built multipliers vs. the count of DSP slices:

```plot
{"title": "Multiplier cost: LUT-built (~N^2) vs DSP slices used", "xLabel": "operand width N (bits)", "yLabel": "resource units", "xRange": [4, 32], "yRange": [0, 1100], "grid": true, "functions": [{"expr": "x^2", "label": "LUTs if built from logic (~N^2)", "color": "#dc2626"}, {"expr": "ceil(x/18)*ceil(x/18)*40", "label": "equivalent if you ran out of DSPs", "color": "#94a3b8"}, {"expr": "ceil(x/18)*ceil(x/18)*5", "label": "DSP-slice path (much cheaper)", "color": "#16a34a"}]}
```

The lesson: **map arithmetic onto DSP slices** and memories onto **BRAM**. A
design that "ran out of LUTs" has often just failed to use the hardened blocks.

## Inferring a block RAM

Write memory with a **registered read** and the tool infers BRAM instead of
building it from flip-flops:

```systemverilog
module bram #(parameter int AW = 10, DW = 32) (
    input  logic            clk, we,
    input  logic [AW-1:0]   addr,
    input  logic [DW-1:0]   din,
    output logic [DW-1:0]   dout
);
  logic [DW-1:0] mem [0:(1<<AW)-1];
  always_ff @(posedge clk) begin
    if (we) mem[addr] <= din;
    dout <= mem[addr];          // registered read -> infers BRAM
  end
endmodule
```

```python
# Model a single-port synchronous RAM (read appears one cycle late).
depth = 1 << 10
mem = [0] * depth
dout = 0
# write 0xABCD to addr 5, then read it back next "cycle"
mem[5] = 0xABCD
dout = mem[5]
print(hex(dout))  # 0xabcd, one cycle after the address was applied
```

**Real use:** a video scaler buffers lines in BRAM; a 5G channel filter runs
hundreds of taps on DSP slices in parallel; an ML inference accelerator is mostly
DSP slices plus BRAM weight storage. Choosing the right primitive is most of
FPGA performance engineering.

**Next:** telling the tool about pins and clocks - constraints.
