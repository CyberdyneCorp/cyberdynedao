# On-chip interfaces & buses: AXI and the SoC FPGA

Real systems are not one monolithic RTL block - they are many IP cores, often a
**processor**, all talking over a standard **on-chip bus**. On modern FPGAs that
bus is **AXI** (part of ARM's AMBA standard), and the chip is often a **SoC
FPGA**: hard ARM cores next to programmable logic on one die.

## The AXI family

| Variant | Use | Style |
|---------|-----|-------|
| **AXI4 (full)** | high-throughput, burst memory access | address + burst data channels |
| **AXI4-Lite** | simple register access (control/status) | one word at a time |
| **AXI4-Stream** | continuous data flow (no addresses) | valid/ready handshake |

AXI uses independent **read and write channels**, each with its own valid/ready
handshake, so reads and writes and address/data can overlap - that concurrency is
what gives it bandwidth.

```mermaid
flowchart LR
  CPU["ARM cores (PS)"] -->|AXI| INTC["AXI interconnect"]
  INTC -->|AXI-Lite| REGS["your control registers (PL)"]
  INTC -->|AXI| DDR["DDR memory controller"]
  INTC -->|AXI-Stream| ACC["your accelerator (PL)"]
```

## The SoC FPGA: best of both worlds

Devices like the **Zynq** (AMD) and **SoC FPGAs** (Intel) put a hard **processing
system (PS)** - real ARM Cortex cores running Linux - beside the **programmable
logic (PL)**. Software runs the slow, irregular control on the CPU; the FPGA
fabric does the fast, parallel, deterministic work; they share memory over AXI.

This split is the dominant pattern in modern embedded systems: the CPU configures
and orchestrates an accelerator you built in the fabric, and reads results back
through memory-mapped AXI-Lite registers.

## Bandwidth: bursts amortize the address overhead

AXI bursts move many beats per address. Effective bandwidth vs **burst length**
$L$ (with per-transaction overhead $h$ cycles) at a bus width $W$ bytes and clock
$f$:

$$BW = W f\,\frac{L}{L + h}.$$

```plot
{"title": "AXI effective bandwidth vs burst length (slide overhead cycles)", "xLabel": "burst length L (beats)", "yLabel": "fraction of peak bandwidth", "xRange": [1, 64], "yRange": [0, 1.05], "grid": true, "controls": [{"name": "h", "range": [1, 16], "value": 6, "label": "per-transaction overhead h (cycles)"}], "functions": [{"expr": "x/(x + h)", "label": "BW / peak"}]}
```

Short bursts waste the bus on addressing overhead; long bursts approach peak.

```systemverilog
// An AXI4-Lite register read responds with a single data beat:
always_ff @(posedge clk)
  if (arvalid && arready) rdata <= regfile[araddr[7:2]];  // word-addressed
```

```python
# Effective AXI bandwidth for a 128-bit bus at 200 MHz vs burst length.
W_bytes, f = 16, 200e6
peak = W_bytes * f / 1e9    # GB/s
h = 6
for L in (1, 4, 16, 64, 256):
    bw = peak * L / (L + h)
    print(f"burst {L:3d}: {bw:.2f} GB/s ({100*L/(L+h):.0f}% of peak)")
```

**Real use:** a Zynq-based camera runs Linux on the ARM cores for networking and
config while the fabric does real-time image processing, streaming results to DDR
over AXI - the template for drones, medical imaging, and industrial vision.

**Next:** simulate clock-domain crossing and pipeline speed yourself.
