# What is an embedded system & MCU anatomy

An **embedded system** is a computer hidden inside a product to do one job: a
washing machine controller, a car's engine ECU, a pacemaker, a drone flight
controller, a smart thermostat. You never "boot it up" - it just runs. At its
heart is a **microcontroller (MCU)**: a whole computer on one chip.

## What is on the chip

| Block | Role | Typical Cortex-M part |
|-------|------|-----------------------|
| **CPU core** | runs instructions | ARM Cortex-M0/M3/M4 |
| **Flash** | non-volatile **program** storage | 16 KB - 2 MB |
| **RAM (SRAM)** | volatile **data** (variables, stack) | 2 KB - 512 KB |
| **Peripherals** | GPIO, timers, ADC, UART, SPI, I2C, DMA | dozens |
| **Clock + power** | oscillators, PLL, regulators | on-chip |

A microcontroller differs from the microprocessor in your laptop: the MCU has
flash, RAM, and peripherals **on the same die**, runs without an operating
system, and is measured in kilobytes and milliwatts, not gigabytes and watts.

## Harvard vs von Neumann

- **von Neumann** - one bus for instructions and data (your PC).
- **Harvard** - separate program and data paths, so the CPU can fetch an
  instruction and a datum at the same time. Most MCUs are Harvard-ish, which is
  why code runs from flash while variables live in RAM.

```mermaid
flowchart LR
  CPU["Cortex-M CPU"] --- FLASH["flash (program)"]
  CPU --- RAM["SRAM (data)"]
  CPU --- PERIPH["peripherals: GPIO / timers / ADC / UART"]
  CLK["clock + power"] --- CPU
```

## A bit of history

- **1971 - Intel 4004**, the first single-chip CPU, built for a calculator.
- **1976 - Intel 8048**, an early true microcontroller (CPU + RAM + I/O on one
  chip); the **8051** (1980) became the most-cloned MCU ever.
- **2004 - ARM Cortex-M**, a family designed for embedded: deterministic, low
  power, easy interrupts. Today it dominates - it is the CPU inside STM32, the
  Raspberry Pi Pico (RP2040), Nordic radios, and countless others.

## The throughline of this course

A modern car has 50-100 MCUs; a phone has dozens. They all share the same
skeleton: a CPU executes firmware from flash, reads sensors and drives outputs
through peripherals, and reacts to the world in real time. Memory sizes scale
with the job - watch how RAM grows with the task:

```plot
{"title": "MCU RAM needed grows roughly with task complexity", "xLabel": "task complexity (relative)", "yLabel": "RAM needed (KB)", "xRange": [1, 10], "yRange": [0, 260], "grid": true, "controls": [{"name": "k", "range": [1, 4], "value": 2, "label": "data per feature (KB)"}], "functions": [{"expr": "k*x*x", "label": "RAM ~ k * complexity^2"}]}
```

**Next:** talking to peripherals through memory-mapped registers.
