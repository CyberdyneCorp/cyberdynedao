# The memory hierarchy and buses

A CPU is starved without memory to feed it -- but fast memory is small and
expensive, while big memory is slow. The fix is a **hierarchy**: layers that get
larger and slower as you move away from the core.

| Level | Typical size | Typical latency | Technology |
|-------|--------------|-----------------|------------|
| Registers | ~1 KB | <1 ns | flip-flops |
| L1 cache | tens of KB | ~1 ns | SRAM |
| L2/L3 cache | KB to MB | a few ns | SRAM |
| Main memory (RAM) | GB | ~100 ns | DRAM |
| Storage (SSD/disk) | TB | microseconds-ms | flash / magnetic |

Cost-per-bit and latency both climb steeply as you go up. Slide the level and
watch latency grow roughly geometrically:

```plot
{"title": "Memory hierarchy: latency rises with distance from the core", "xLabel": "hierarchy level (0=register .. 4=storage)", "yLabel": "relative latency (log-ish)", "xRange": [0, 4], "yRange": [0, 1100], "grid": true, "functions": [{"expr": "pow(6, x)/3", "label": "relative access latency"}]}
```

## RAM vs ROM

- **RAM** (read/write, volatile) -- holds running programs and data; **DRAM** for
  bulk, **SRAM** for caches.
- **ROM / flash** (mostly read, non-volatile) -- holds firmware and boot code; a
  microcontroller's program lives here.

## Buses: address, data, control

A **bus** is the shared set of wires that carries information between the CPU,
memory, and I/O. Three logical groups:

- **Address bus** -- which location (its width sets the max addressable memory:
  $2^{\text{bits}}$).
- **Data bus** -- the bits being read or written.
- **Control bus** -- read/write strobes, clock, interrupt lines.

```mermaid
flowchart LR
  CPU["CPU"] -->|address| MEM["memory"]
  CPU -->|control| MEM
  CPU <-->|data| MEM
```

## von Neumann vs Harvard

- **von Neumann** -- one memory and one bus for **both** instructions and data.
  Simple, flexible, but the single bus is a bottleneck (the "von Neumann
  bottleneck").
- **Harvard** -- **separate** instruction and data memories/buses, so the CPU can
  fetch an instruction and read data at the same time. Most CPUs are von Neumann
  at the main-memory level but **Harvard at the L1 cache** (split I-cache and
  D-cache) -- the best of both.

```python
# Address-bus width sets the addressable range
for bits in (16, 20, 32):
    print(bits, "bits ->", 2 ** bits, "addressable bytes")
```

**Next:** writing instructions by hand -- assembly basics.
