# Applications, use cases, and the throughline

Everything in this track shows up, by name, in the systems you use every day. This
final lesson connects the ideas to concrete machines.

## Where each idea lives in real hardware

| Concept | Real-world application |
|---------|------------------------|
| ISA stability | x86 binaries from the 1990s still run; Apple shifted Macs to ARM while keeping software working |
| Pipelining + ILP | every laptop/phone core; Apple M-series and AMD Zen issue many instructions per cycle |
| Branch prediction | the **Spectre/Meltdown** vulnerabilities exploited *speculative* execution -- security meets microarchitecture |
| Caches + locality | database and game engines are tuned for cache-friendly data layout (struct-of-arrays, tiling) |
| Virtual memory | process isolation in every OS; containers and VMs; memory-mapped files; `malloc` overcommit |
| MESI coherence | every multicore phone and server; lock-free data structures depend on it |
| SIMD / GPU / TPU | training and serving LLMs, image generation, video codecs, scientific simulation |
| Roofline model | ML engineers use it to decide whether a kernel needs more compute or more bandwidth |
| SoC + NoC | the chip in your phone, your car's ECUs, datacenter accelerators |

## Three worked use cases

- **Training a neural network.** Dominated by matrix multiply -> run on GPUs/TPUs
  (systolic arrays, SIMT). The roofline says raise arithmetic intensity via
  tiling; multi-GPU scaling is bounded by Amdahl (the serial setup) and by
  coherence/communication. Mixed precision trades accuracy for throughput.
- **A high-frequency trading engine.** Latency is everything: keep the hot path in
  L1/L2 (locality), avoid unpredictable branches (branchless code), pin threads to
  cores to avoid coherence traffic and false sharing, and bypass the OS with
  kernel-bypass networking.
- **An IoT temperature sensor.** A tiny Cortex-M MCU, Harvard, no MMU. Sleeps most
  of the time; an **interrupt** from a timer or the radio wakes it (polling would
  drain the battery). Memory-mapped peripherals read the ADC. Every joule counts.

## The throughline

A computer is **bits moving under a clock**: an ISA defines what the bits mean, a
datapath executes them, a pipeline overlaps them, ILP and multicore do more at
once, caches and virtual memory bridge the speed gap to memory, accelerators
specialize for data-parallel work, and an SoC integrates it all under a power
budget. Two laws bound everything: the **memory wall** (compute outran memory, so
hierarchy and locality rule) and **Amdahl's law** (the serial part limits every
parallel speedup). The implementations change every year; these principles do not.

> **Practical insight:** whatever you build -- a web service, a game, an ML model,
> an embedded controller -- performance comes from matching your data and control
> flow to the machine: feed the caches, predict the branches, parallelize the
> independent work, and respect the serial bottleneck.
