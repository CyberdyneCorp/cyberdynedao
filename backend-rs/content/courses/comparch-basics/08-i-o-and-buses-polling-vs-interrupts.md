# I/O and buses: polling vs interrupts

A CPU that only computes is useless -- it must read sensors, drive displays, and
move data to storage and the network. There are two big questions: **how** does
the CPU address a device, and **how** does it know a device needs attention?

## Memory-mapped I/O

The dominant scheme is **memory-mapped I/O (MMIO)**: device registers live at
ordinary memory addresses. To turn on an LED you just *write* to a magic address;
to read a button you *read* one. No special instructions -- the same `lw`/`sw`
work. (x86 also has a separate **port I/O** address space, the legacy
alternative.)

```c
/* Memory-mapped GPIO on a microcontroller */
#define GPIO_OUT (*(volatile unsigned int *)0x40020014)
GPIO_OUT |= (1 << 5);   /* set bit 5 high -> LED on */
```

```python
# Python model of an MMIO write into a device-register map
regs = {0x40020014: 0}
def mmio_write(addr, value):
    regs[addr] = value
mmio_write(0x40020014, 1 << 5)
print(hex(regs[0x40020014]))   # 0x20
```

The `volatile` keyword in C is essential: it tells the compiler the value can
change outside the program's control, so it must not cache or reorder the access.

## Polling vs interrupts

How does the CPU learn that a key was pressed or a byte arrived?

- **Polling** -- the CPU repeatedly reads a status register in a loop. Simple and
  predictable, but it **burns cycles** spinning and adds latency proportional to
  the poll period.
- **Interrupts** -- the device raises a line; the CPU finishes the current
  instruction, jumps to an **interrupt service routine (ISR)**, handles the event,
  and returns. Efficient -- the CPU does real work until something actually
  happens.

```mermaid
stateDiagram-v2
  [*] --> Running
  Running --> ISR: device asserts IRQ
  ISR --> Running: iret (restore state)
  Running --> Running: poll loop (wastes cycles)
```

## The cost trade-off

Polling wastes CPU on idle checks; interrupts add a fixed **handler overhead** per
event (save/restore state, jump). For rare events, interrupts win big; for very
frequent events, the per-interrupt overhead can dominate and polling (or DMA)
wins. Slide the event rate and watch the crossover:

```plot
{"title": "CPU spent on I/O: polling vs interrupts (slide overhead)", "xLabel": "events per second (thousands)", "yLabel": "CPU fraction spent on I/O", "xRange": [0, 100], "yRange": [0, 1.1], "grid": true, "controls": [{"name": "ovh", "range": [1, 20], "value": 5, "label": "interrupt overhead (us)"}], "functions": [{"expr": "0.5", "label": "polling (fixed spin cost)", "color": "#2563eb"}, {"expr": "min(1, x*ovh/1000)", "label": "interrupts (grows with rate)", "color": "#dc2626"}]}
```

## DMA: cut the CPU out of the loop

For bulk transfers (disk, network, audio), a **DMA controller** moves blocks
between a device and memory on its own, interrupting the CPU only when the whole
transfer is done. That's how a modern machine streams gigabytes without melting
the core.

> **Practical insight:** real systems layer all three -- interrupts to *notice*
> an event, DMA to *move* the bulk data, and a tiny bit of polling for the
> lowest-latency tight loops.

**Next:** build a tiny CPU and watch it run.
