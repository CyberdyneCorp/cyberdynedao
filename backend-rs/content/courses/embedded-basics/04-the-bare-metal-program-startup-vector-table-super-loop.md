# The bare-metal program: startup, vector table & super-loop

On a PC an operating system loads and starts your program. On a bare-metal MCU,
**there is no OS** - your firmware is everything, and you must understand exactly
how the CPU comes alive.

## Reset and the vector table

When power is applied (or reset is pressed), a Cortex-M does something very
specific: it reads two 32-bit words from the start of flash.

1. The **first word** is the initial **stack pointer**.
2. The **second word** is the **reset vector** - the address of `Reset_Handler`.

Those words live in the **vector table**: an array of handler addresses, one per
exception and interrupt, that the hardware indexes into automatically.

```mermaid
flowchart TB
  RST["power-on / reset"] --> SP["load initial stack pointer (word 0)"]
  SP --> RH["jump to Reset_Handler (word 1)"]
  RH --> INIT["copy .data to RAM, zero .bss"]
  INIT --> MAIN["call main()"]
```

## Startup code

Before `main()` can run, the **startup code** (often `startup.s` plus a tiny C
routine) must: copy initialised variables from flash into RAM (the `.data`
section), zero out uninitialised globals (`.bss`), set up the clock, and only
then call `main()`. The **linker script** decides what goes in flash vs RAM.

## The super-loop

A `main()` in embedded almost never returns - it loops forever:

```c
int main(void) {
    clock_init();
    gpio_init();
    while (1) {            // the super-loop: runs until power is removed
        read_sensors();
        update_outputs();
    }
}
```

```python
# The same shape, simulated (one frame of the loop per iteration):
clock_init = lambda: None
while True:
    sensors = read_sensors()
    update_outputs(sensors)
    break   # a real MCU never breaks; it runs forever
```

## Polling vs interrupts

Inside that loop you get information two ways:

- **Polling** - repeatedly *ask* a peripheral ("is the button pressed yet?").
  Simple, but wastes CPU and may miss fast events.
- **Interrupts** - the peripheral *tells* the CPU by triggering an **ISR**
  (Interrupt Service Routine), which preempts the loop, handles the event, and
  returns. Responsive and power-efficient, but harder to reason about.

A polling loop's response time depends on how long one loop iteration takes -
add work and your worst-case latency grows linearly:

```plot
{"title": "Polling latency grows with super-loop work per pass", "xLabel": "tasks in the loop", "yLabel": "worst-case response (ms)", "xRange": [1, 20], "yRange": [0, 22], "grid": true, "controls": [{"name": "ms", "range": [0.2, 2], "value": 1, "label": "time per task (ms)"}], "functions": [{"expr": "ms*x", "label": "latency = tasks * time-per-task"}]}
```

> **Practical insight:** start with a clean super-loop; move only the
> **time-critical or rare** events to interrupts. A loop that does too much grows
> sluggish; an interrupt that does too much starves the loop.

**Next:** counting time precisely with timers and PWM.
