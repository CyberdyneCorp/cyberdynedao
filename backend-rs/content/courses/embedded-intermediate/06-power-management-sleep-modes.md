# Power management & sleep modes

A coin-cell sensor or a wearable must run for months on a tiny battery. The CPU
is idle most of the time, so the art is **sleeping aggressively** and waking only
when needed.

## Where the power goes

MCU current has two parts: **dynamic** power, proportional to clock frequency and
to capacitance switching each cycle, and **static** (leakage) power that flows
even when idle. Dynamic power scales with the square of voltage and linearly with
frequency:

$$P_{dynamic} = C\,V^2 f.$$

So halving the clock roughly halves dynamic power - clock down when you can:

```plot
{"title": "Dynamic power scales with clock frequency (slide voltage)", "xLabel": "clock frequency (MHz)", "yLabel": "dynamic power (relative)", "xRange": [1, 48], "yRange": [0, 12], "grid": true, "controls": [{"name": "V", "range": [1, 3.3], "value": 3.3, "label": "core voltage (V)"}], "functions": [{"expr": "0.02*V*V*x", "label": "P = C V^2 f"}]}
```

## Clock gating and the sleep ladder

Two big levers:

- **Clock gating** - turn off the clock to peripherals you are not using. No
  clock means almost no dynamic power in that block.
- **Sleep modes** - a ladder from light to deep, trading wake-up speed for
  current:

| Mode | What is on | Wake-up | Typical current |
|------|------------|---------|-----------------|
| **Run** | everything | -- | mA |
| **Sleep** | CPU clock off, peripherals on | instant (any IRQ) | ~hundreds uA |
| **Stop** | clocks off, RAM kept | fast (a few us) | ~uA |
| **Standby** | almost all off, RAM lost | slow (reset-like) | ~nA-uA |

The deeper you sleep, the lower the average current but the longer the wake-up.
The classic pattern: do a quick burst of work, then **sleep until the next
interrupt** (a timer tick or a pin edge).

```c
// Burst-then-sleep: handle the event, then halt the CPU until the next IRQ
handle_event();
__WFI();              // Wait For Interrupt: CPU sleeps; an IRQ wakes it
```

```python
# Average current = duty * active + (1 - duty) * sleep
active_mA, sleep_mA = 10.0, 0.005
duty = 0.02                                  # awake 2% of the time
avg_mA = duty * active_mA + (1 - duty) * sleep_mA
months = (220.0 / avg_mA) / 24 / 30          # 220 mAh coin cell
```

> **Practical insight:** the **average** current sets battery life, and it is
> dominated by how often and how long you are awake. Wake, work fast, sleep -
> and gate every peripheral you are not actively using.

**Next:** structuring firmware as events and states.
