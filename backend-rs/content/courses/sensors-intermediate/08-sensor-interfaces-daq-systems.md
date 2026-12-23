# Sensor interfaces & DAQ systems

A **data acquisition** (DAQ) system is the full chain from physical phenomenon to
stored numbers. Real systems are built from standard building blocks, and knowing
the blocks lets you read any datasheet.

```mermaid
flowchart LR
  SENS["sensor"] --> AFE["analog front-end (amp + filter)"]
  AFE --> MUX["multiplexer"]
  MUX --> SH["sample & hold"]
  SH --> ADC["ADC"]
  ADC --> MCU["MCU / processor"]
  MCU --> LOG["storage / network"]
```

## The analog front-end (AFE)

The AFE is everything between the sensor and the ADC: amplification,
filtering/anti-aliasing, level shifting, and often a **multiplexer** so one ADC
can serve many channels in turn. Integrated AFE chips bundle all of this for a
specific sensor class (bridges, thermocouples, biopotentials).

## Digital sensor interfaces: I2C and SPI

Many modern sensors do the conversion *inside the chip* and hand you a digital
number over a serial bus:

| Bus | Wires | Speed | Devices | Best for |
|-----|-------|-------|---------|----------|
| **I2C** | 2 (SDA, SCL) | ~0.1-3.4 MHz | many (addressed) | slow sensors, many on one bus |
| **SPI** | 4 (MOSI/MISO/SCK/CS) | tens of MHz | per chip-select | fast ADCs, displays |

I2C trades speed for wiring simplicity (two shared wires, each device has an
address); SPI is faster but needs a chip-select line per device.

## Sample timing matters

The **sample rate** must clear Nyquist for your fastest signal, but timing
*quality* matters too. **Jitter** (random variation in when samples are taken)
acts like noise, worse at high frequencies. For multi-channel systems, decide
whether channels are **simultaneously sampled** (each has its own sample-and-hold
- vital for phase between channels) or **multiplexed** (read in sequence, with a
small skew between channels).

```plot
{"title": "Channel scan timing: a 4-channel multiplexed acquisition", "xLabel": "time (microseconds)", "yLabel": "channel", "xRange": [0, 40], "yRange": [0, 5], "grid": true, "series": [{"points": [[2, 1], [12, 2], [22, 3], [32, 4]], "label": "sample instants (one per channel)", "color": "#2563eb"}]}
```

```matlab
fs = 1000;                        % 1 kHz per channel
nch = 4;
mux_rate = fs*nch;                % ADC must run 4 kHz to scan 4 channels
sample_period = 1/fs;             % 1 ms between samples of a given channel
```

```python
fs, nch = 1000, 4
mux_rate = fs*nch                 # ADC scans all channels
sample_period = 1/fs              # 1 ms per channel sample
```

> **Practical insight:** if you need true phase relationships between channels
> (e.g. power measurement, vibration with multiple accelerometers), insist on
> **simultaneous sampling** - a multiplexed scan introduces a channel-to-channel
> time skew that corrupts phase.

**Next:** see quantization noise and oversampling gain for yourself.
