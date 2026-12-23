# Soft processors & the embedded FPGA SoC

You can build an *entire CPU* out of FPGA fabric - a **soft processor**. It runs
slower than a hard ARM core, but it costs only LUTs, you can have *many*, and you
can customize the instruction set. This turns an FPGA into a programmable
**system-on-chip** you define.

## The soft-core options

| Core | Origin | Notes |
|------|--------|-------|
| **MicroBlaze** | AMD/Xilinx | mature 32-bit RISC, rich peripherals |
| **Nios V / Nios II** | Intel | Nios V is RISC-V based |
| **RISC-V** (VexRiscv, Rocket, PicoRV32) | open ISA | open, customizable, no license fee |

**RISC-V** is the momentum pick: an **open instruction set** you can extend with
custom instructions that drop straight into the fabric beside the core - exactly
the kind of hardware/software co-design FPGAs are built for.

```mermaid
flowchart LR
  CORE["soft CPU (RISC-V)"] -->|AXI/Wishbone| BUS["on-chip bus"]
  BUS --> ROM["instruction memory (BRAM)"]
  BUS --> UART["UART"]
  BUS --> ACC["custom accelerator (your RTL)"]
  BUS --> GPIO["GPIO / timers"]
```

## Bare-metal vs OS

- **Bare-metal** - no OS; your C `main()` owns the machine. Lowest latency, fully
  deterministic - ideal for tight control loops.
- **RTOS** (FreeRTOS) - tasks and scheduling for moderately complex firmware.
- **Linux** - on a *hard* core (Zynq PS) or a big soft core; full networking and
  filesystems for the control plane.

## Hard vs soft: a cost/performance tradeoff

A hard core (Zynq ARM) runs ~1 GHz; a soft RISC-V on fabric runs ~100-200 MHz but
costs only a few thousand LUTs, so you can instantiate several. Throughput when
you scale *count* of soft cores vs one fast hard core:

```plot
{"title": "Aggregate MIPS: many soft cores vs one hard core (slide soft clock)", "xLabel": "number of soft cores", "yLabel": "aggregate MIPS", "xRange": [1, 16], "yRange": [0, 3500], "grid": true, "controls": [{"name": "fsoft", "range": [50, 250], "value": 120, "label": "soft-core clock (MHz)"}], "functions": [{"expr": "fsoft*0.8*x", "label": "N soft cores (~0.8 MIPS/MHz each)"}, {"expr": "1000*0.9*1", "label": "one 1 GHz hard core", "color": "#dc2626"}]}
```

Soft cores win on *parallel*, customizable, deterministic work; the hard core
wins on single-thread speed and running Linux.

```systemverilog
// A custom instruction hook: the soft core hands operands to your RTL.
// (sketch of a RISC-V custom-opcode functional unit)
always_ff @(posedge clk)
  if (custom_valid) result <= popcount(rs1) + popcount(rs2);  // 1-cycle insn
```

```c
// On the soft core, that custom instruction is just a function call:
// int r = __builtin_custom_popcount(a, b);   // runs in hardware, 1 cycle
```

**Real use:** soft cores run housekeeping inside big FPGA designs (config,
calibration, slow control) so you do not waste a precious hard core; RISC-V soft
cores are the basis of open silicon research and security-hardened controllers.

**Next:** writing accelerators in C instead of RTL - high-level synthesis.
