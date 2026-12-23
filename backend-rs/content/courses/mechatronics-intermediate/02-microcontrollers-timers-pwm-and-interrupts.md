
# Microcontrollers: timers, PWM and interrupts

The **microcontroller** (MCU) is the brain: a CPU, flash, RAM and a rich set of peripherals on one chip (ARM Cortex-M, AVR, ESP32). Two peripherals dominate mechatronics.

**PWM (pulse-width modulation)** emulates an analog level by switching a digital pin fast and varying its **duty cycle** $D$. The average delivered voltage is $\bar V=D\,V_{cc}$ — this is how you set motor speed or LED brightness with a binary pin. A timer counts to a period value (setting frequency) and toggles the pin at a compare value (setting duty).

**Interrupts** give deterministic timing. Rather than polling, the MCU runs an **interrupt service routine (ISR)** on an event — a timer overflow drives the control loop at an exact rate; an encoder edge increments a counter without missing pulses. Keep ISRs short and never block in them.

```mermaid
flowchart LR
  T[Timer overflow at fs] --> ISR[Control ISR]
  ISR --> RD[Read ADC / encoder]
  RD --> CTL[Compute control u]
  CTL --> PWM[Update PWM duty]
```

```python
# Map a control output u in [0,1] to a 16-bit timer compare value
def duty_to_compare(u, period_ticks):
    u = max(0.0, min(1.0, u))
    return int(round(u * period_ticks))

period = 1000                # timer top -> sets PWM frequency
print(duty_to_compare(0.30, period))   # 30% duty -> 300 ticks
```

A real-time loop needs a fixed, jitter-free $T_s$; a timer ISR provides exactly that.

**Next:** letting devices talk over digital buses.
