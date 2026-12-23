# Applications & the throughline

Everything in this track converges on real products. Embedded systems are the
quiet majority of all computers made - billions of MCUs ship every year, almost
none of them ever seen by a user.

## Where this knowledge ships

| Domain | What the MCU does | Skills it leans on |
|--------|-------------------|--------------------|
| **IoT / wearables** | read sensors, sleep, send data over radio | ADC, I2C/SPI, sleep modes, power budget |
| **Automotive** | engine/brake/airbag control, CAN bus | hard real-time, watchdog, RTOS, safety |
| **Robotics / drones** | motor control, IMU fusion, fast loops | PWM, timers, interrupts, DMA, scheduling |
| **Medical** | pacemakers, infusion pumps, monitors | reliability, watchdog, testing/HIL |
| **Industrial** | PLCs, motor drives, instrumentation | buses, real-time, FSMs |
| **Consumer** | appliances, toys, power tools | super-loop, FSM, PWM, cost focus |

## A worked example: a fitness wearable

It ties the whole course together:

- An **ADC** + I2C sensors read heart rate and motion.
- Most of the time the MCU is in a deep **sleep mode**, waking on a **timer**
  interrupt to sample - that is what makes a tiny battery last days (the
  power-budget math from the Intermediate course).
- A **DMA**-fed buffer collects accelerometer samples while the CPU sleeps.
- An **RTOS** (or a tidy FSM) juggles sampling, a step-counting algorithm, the
  display, and a **BLE** radio stack.
- A **watchdog** guarantees it reboots rather than freezing on your wrist.

Battery life is dominated by the **duty cycle** of being awake - the single
number a wearable's firmware fights for:

```plot
{"title": "Wearable battery life vs awake duty cycle (220 mAh, slide active draw)", "xLabel": "awake duty cycle (%)", "yLabel": "battery life (days)", "xRange": [0.2, 10], "yRange": [0, 60], "grid": true, "controls": [{"name": "act", "range": [3, 20], "value": 8, "label": "active current (mA)"}], "functions": [{"expr": "(220/((x/100)*act + (1 - x/100)*0.01))/24", "label": "life (days)"}]}
```

## Trends to watch

- **Security** - connected devices need secure boot, signed firmware, and crypto
  accelerators; an unpatched IoT device is a liability.
- **Edge AI / TinyML** - running small neural nets on the MCU itself (keyword
  spotting, anomaly detection) without the cloud.
- **Functional safety** - standards (ISO 26262 automotive, IEC 62304 medical)
  formalize the watchdog, testing, and redundancy practices above.

## The throughline

A CPU runs firmware from flash, reads the world through peripherals (GPIO, ADC,
buses), reacts in real time via interrupts and timers, organizes itself with
state machines or an RTOS, moves bulk data with DMA, sips power by sleeping, and
proves itself with debugging and tests. From a 1 KB sensor node to a safety-
critical ECU, the skeleton is the same - only the scale changes. That is the
discipline of embedded systems.

**Next:** the final check.
