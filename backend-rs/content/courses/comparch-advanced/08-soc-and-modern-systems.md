# SoC and modern systems

A modern chip is no longer "a CPU". It is a **System-on-Chip (SoC)**: cores,
caches, memory controllers, accelerators, and I/O, all integrated and talking over
an on-chip network. Think of the chip in a phone, a car, or a laptop.

## What's on a typical SoC

```mermaid
flowchart TB
  subgraph SoC
    CPU["CPU cluster (big.LITTLE cores)"]
    GPU["GPU"]
    NPU["NPU / ML accelerator"]
    MC["memory controller -> DRAM"]
    IO["I/O: USB, PCIe, display, radios"]
    NOC["network-on-chip (interconnect)"]
  end
  CPU --- NOC
  GPU --- NOC
  NPU --- NOC
  MC --- NOC
  IO --- NOC
```

## Memory controllers

The **memory controller** turns load/store requests into the precise DRAM command
sequences (activate, read/write, precharge), schedules them for bandwidth, and
handles refresh. It is a major performance lever -- reordering requests to exploit
open DRAM rows can multiply effective bandwidth.

## Network-on-chip (NoC)

With dozens of blocks on one die, a single shared bus can't keep up. A
**network-on-chip** routes packets between blocks over a mesh or ring of routers,
just like a tiny internet inside the chip -- scalable bandwidth and locality-aware
routing.

## Microcontroller vs application SoC

- A **microcontroller (MCU)** -- e.g. an ARM Cortex-M, an ESP32, an AVR -- packs a
  simple core, on-chip flash and SRAM, and peripherals (timers, ADC, GPIO, UART,
  SPI, I2C). Often Harvard, no MMU, runs bare-metal or an RTOS. It is the brain of
  appliances, sensors, and IoT devices.
- An **application SoC** -- e.g. a phone's Apple A-series/Snapdragon -- has
  multi-core OoO CPUs, GPU, NPU, an MMU and full OS (Linux/Android/iOS), and
  gigabytes of DRAM.

Heterogeneity is the theme: **big.LITTLE** pairs fast power-hungry cores with slow
efficient ones, and the scheduler migrates work to balance performance and battery.
Energy efficiency now matters as much as raw speed -- slide the performance target
and watch dynamic power rise steeply (it grows with voltage squared times frequency):

```plot
{"title": "Dynamic power vs clock frequency (P ~ f^3 region), slide efficiency", "xLabel": "relative clock frequency", "yLabel": "relative dynamic power", "xRange": [0, 2], "yRange": [0, 9], "grid": true, "controls": [{"name": "eff", "range": [1, 3], "value": 1, "label": "process efficiency factor"}], "functions": [{"expr": "pow(x,3)/eff", "label": "dynamic power (V^2 f, V ~ f)"}]}
```

```c
/* Bare-metal MCU: configure a peripheral via memory-mapped registers,
   no OS in sight. */
volatile uint32_t *TIMER_CTRL = (uint32_t *)0x40000000;
*TIMER_CTRL = 0x1;   /* start the timer */
```

```python
# Why higher clocks cost so much: dynamic power ~ C * V^2 * f, and V scales with f
def dynamic_power(freq, cap=1.0):
    voltage = freq            # voltage roughly tracks frequency
    return cap * voltage ** 2 * freq
print(dynamic_power(1.0), dynamic_power(1.5))   # 1.0 vs ~3.4
```

> **Practical insight:** because dynamic power rises roughly with the cube of
> frequency, two cores at half the clock can do the same work for far less power
> than one core at full clock -- the physics that drove the multicore era and
> mobile's efficiency cores.

**Next:** real applications and the throughline.
