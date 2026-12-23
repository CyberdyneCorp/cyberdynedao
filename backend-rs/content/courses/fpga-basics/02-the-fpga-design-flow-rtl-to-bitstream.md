# The FPGA design flow: RTL to bitstream

You do not draw gates by hand. You **describe behaviour** in an HDL (hardware
description language) and a toolchain turns it into a **bitstream** - the file
that programs every LUT, flip-flop, and routing switch on the chip.

## The pipeline

```mermaid
flowchart LR
  RTL["RTL (SystemVerilog/VHDL)"] --> SYN["synthesis -> netlist of LUTs/FFs"]
  SYN --> MAP["technology map to this chip's primitives"]
  MAP --> PNR["place & route (assign blocks, wire them)"]
  PNR --> STA["static timing analysis"]
  STA --> BIT["bitstream generation"]
  BIT --> FPGA["configure the FPGA"]
```

1. **RTL** - you write *register-transfer level* code: what logic sits between
   registers, what happens each clock edge.
2. **Synthesis** - translates RTL into a **netlist** of generic gates, then maps
   it onto *this* chip's LUTs, flip-flops, block RAM, and DSP slices.
3. **Place-and-route (P&R)** - decides *where* each LUT/FF physically goes and
   programs the routing switches to wire them together. This is the slow,
   NP-hard part.
4. **Static timing analysis (STA)** - checks every path meets the clock; reports
   the maximum frequency $F_{max}$ (Intermediate course).
5. **Bitstream** - the final binary, loaded over JTAG or from flash at power-up.

## The compile-time wall

P&R effort (and runtime) grows steeply as the chip fills up. A handy mental model
of place-and-route runtime vs. **device utilization** $u$ (fraction full):

$$T(u) \approx \frac{T_0}{(1 - u)^{2}}.$$

```plot
{"title": "Place-and-route runtime explodes as the device fills (slide T0)", "xLabel": "device utilization u (fraction full)", "yLabel": "relative P&R time", "xRange": [0, 0.95], "yRange": [0, 40], "grid": true, "controls": [{"name": "T0", "range": [0.5, 3], "value": 1, "label": "base time T0"}], "functions": [{"expr": "T0/(1 - x)^2", "label": "P&R time"}]}
```

This is why FPGA builds can take minutes to *hours* (vs. seconds for a software
compile) - and why keeping utilization below ~80% keeps timing closure and
runtimes sane.

## The toolchains

| Vendor / project | Tool | Devices |
|------------------|------|---------|
| **AMD/Xilinx** | **Vivado** (and Vitis) | 7-series, UltraScale, Versal |
| **Intel/Altera** | **Quartus** | Cyclone, Arria, Stratix, Agilex |
| **Lattice / open** | **Yosys + nextpnr** (open source) | iCE40, ECP5 |

The open-source flow (Yosys for synthesis, nextpnr for P&R, the Project IceStorm
bitstream docs) made FPGAs hackable on a hobby budget - a whole maker ecosystem
runs on $30 iCE40 boards.

```systemverilog
// The thing you actually hand to the toolchain: a clocked blinker.
module top (input logic clk, output logic led);
  logic [24:0] cnt = 0;
  always_ff @(posedge clk) cnt <= cnt + 1;
  assign led = cnt[24];   // toggles slowly
endmodule
```

```python
# Model the same counter to predict the blink rate from the clock frequency.
clk_hz = 12_000_000  # 12 MHz oscillator
toggle_bit = 24
blink_hz = clk_hz / (2 ** (toggle_bit + 1))
print(f"LED toggles at {blink_hz:.2f} Hz")
```

**Next:** writing RTL the synthesizer actually likes.
