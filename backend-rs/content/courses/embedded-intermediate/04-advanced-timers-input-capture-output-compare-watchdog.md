# Advanced timers: input capture, output compare & watchdog

The Basics course used a timer to count and make PWM. The same peripheral has
powerful modes that measure and react to events with hardware precision.

## Input capture - timestamp an edge

In **input capture** the timer **latches its counter value** the instant a pin
edge arrives. Capture two edges and the difference is a precise time interval -
no CPU polling, no jitter. Uses: measuring a pulse width, decoding an RC
receiver, or computing **frequency** from the period between rising edges.

$$f_{signal} = \frac{f_{timer}}{\Delta\text{count}}.$$

A shorter captured period means a higher measured frequency (inverse relation):

```plot
{"title": "Measured frequency from captured period (1 MHz timer)", "xLabel": "captured period (timer counts)", "yLabel": "measured frequency (kHz)", "xRange": [10, 1000], "yRange": [0, 100], "grid": true, "functions": [{"expr": "1000/x", "label": "f = f_timer / delta-count"}]}
```

## Output compare - act at an exact time

**Output compare** flips a pin (or fires an interrupt) the moment the counter
reaches a programmed value - PWM is a special case. It lets you generate precise
edges, one-shot pulses, or periodic events with zero software jitter, because the
**hardware** does the timing.

## The watchdog - the firmware safety net

A **watchdog timer** counts down and **resets the MCU** if it ever reaches zero.
Your firmware must "kick" (reload) it periodically; if the code hangs - stuck in
a loop, crashed in an ISR - the kicks stop and the watchdog reboots the system.
It is mandatory in cars, medical, and industrial gear.

```mermaid
flowchart LR
  RUN["firmware running"] -->|periodic kick| WDT["watchdog counter"]
  WDT -->|reaches 0| RESET["MCU reset"]
  RESET --> RUN
```

```c
// Configure input capture on TIM2 CH1, then read captured period each event
IC_init(TIM2);                       // rising-edge capture into CCR1
uint32_t t1 = capture_wait(TIM2);    // first edge timestamp
uint32_t t2 = capture_wait(TIM2);    // second edge timestamp
uint32_t period = t2 - t1;           // counts between edges
IWDG_kick();                         // pet the watchdog so it does not reset us
```

```python
# Measure frequency from two captured edge timestamps (timer counts)
f_timer = 1_000_000
t1, t2 = 1500, 2500
period = t2 - t1
f_signal = f_timer / period          # 1 kHz
```

> **Practical insight:** always set the watchdog *longer* than your worst-case
> loop, and kick it from **one** well-understood place (not scattered everywhere,
> or a half-hung program keeps petting it and defeats the point).

**Next:** doing more with less - power management and sleep.
