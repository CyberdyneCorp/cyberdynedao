# Timers & PWM

A **timer/counter** is a peripheral that counts clock ticks in hardware,
independent of the CPU. It is how an MCU measures time, generates periodic
interrupts, and produces **PWM** - the workhorse for dimming LEDs, driving
servos, and controlling motor speed.

## Counters and prescalers

A timer increments a counter at the peripheral clock rate. A **prescaler**
divides that clock first, so you can hit slow rates without a huge counter. With
clock $f_{clk}$, prescaler $PSC$, and auto-reload $ARR$, the timer overflows at:

$$f_{tick} = \frac{f_{clk}}{(PSC + 1)(ARR + 1)}.$$

To blink an LED at 1 Hz from a 48 MHz clock you pick $PSC$ and $ARR$ whose
product is 48 million. Slide the prescaler and watch the output frequency drop:

```plot
{"title": "Timer overflow frequency vs prescaler (ARR=999, 48 MHz)", "xLabel": "prescaler PSC", "yLabel": "overflow frequency (Hz)", "xRange": [0, 100], "yRange": [0, 50], "grid": true, "controls": [{"name": "arr", "range": [199, 1999], "value": 999, "label": "auto-reload ARR"}], "functions": [{"expr": "48000000/((x+1)*(arr+1))", "label": "f_overflow"}]}
```

## PWM: pretending to be analog

**Pulse-Width Modulation** drives a pin high for a fraction of each period - the
**duty cycle** $D$ - and low for the rest. The *average* voltage is $D \cdot
V_{cc}$, so a slow load (an LED's brightness, a motor's torque, an RC-filtered
output) behaves as if you fed it an analog value:

$$V_{avg} = D \cdot V_{cc}, \qquad D = \frac{t_{on}}{t_{on} + t_{off}}.$$

Slide the duty cycle and watch the PWM waveform's average rise (the dashed
intuition is the average level):

```plot
{"title": "PWM waveform: average tracks the duty cycle (slide D)", "xLabel": "time (one period)", "yLabel": "pin level", "xRange": [0, 4], "yRange": [-0.2, 1.3], "grid": true, "controls": [{"name": "D", "range": [0.05, 0.95], "value": 0.4, "label": "duty cycle D"}], "functions": [{"expr": "((x - floor(x)) < D)*1", "label": "PWM out"}, {"expr": "D", "label": "average level"}]}
```

## Hobby servo: PWM as position

An RC servo reads a **pulse width**, not a duty cycle: a 20 ms frame with a
1.0-2.0 ms high pulse maps to 0-180 degrees. The angle is linear in pulse width:

```plot
{"title": "Servo angle vs pulse width (1.0-2.0 ms -> 0-180 deg)", "xLabel": "pulse width (ms)", "yLabel": "servo angle (deg)", "xRange": [1, 2], "yRange": [0, 180], "grid": true, "functions": [{"expr": "180*(x - 1)", "label": "angle = 180*(pw - 1ms)"}]}
```

```c
// STM32-style: set PWM duty to 40% on a timer with ARR = 999
TIM3->ARR = 999;          // period
TIM3->CCR1 = 400;         // compare value -> 400/1000 = 40% duty
```

```python
arr = 999
duty = 0.40
ccr1 = round(duty * (arr + 1))   # compare value the timer reloads against
```

> **Practical insight:** higher PWM frequency = smoother averaging and quieter
> motors, but more switching loss. LEDs need >~100 Hz to look steady; motor
> drives often run 16-20 kHz to push the whine above hearing.

**Next:** reading analog signals and noisy buttons.
