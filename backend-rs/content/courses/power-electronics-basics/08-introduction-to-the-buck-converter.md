# Introduction to the buck converter

The **buck converter** is the workhorse step-down DC-DC converter - the circuit
behind nearly every "12 V to 1.2 V for the CPU" rail. It's the PWM switch plus
the LC filter from two lessons ago, made concrete:

```mermaid
flowchart LR
  VIN["Vin"] --> SW["switch (PWM, duty D)"]
  SW --> NODE(("switch node"))
  NODE --> L["inductor L"]
  L --> COUT["Cout"] --> LOAD["Vout to load"]
  NODE --> D["diode (freewheel)"]
  D --> GND["gnd"]
```

When the switch is **on**, the inductor connects to $V_{in}$ and its current
ramps up, delivering energy to the output. When the switch turns **off**, the
inductor's current keeps flowing through the **freewheeling diode**, releasing
its stored energy to the load. The output settles at

$$V_{out} = D\,V_{in}.$$

Slide the duty (and the input) - output scales linearly with $D$:

```plot
{"title": "Buck converter output Vout = D x Vin (slide input voltage)", "xLabel": "duty cycle D", "yLabel": "Vout (V)", "xRange": [0, 1], "yRange": [0, 24], "grid": true, "controls": [{"name": "Vin", "range": [5, 24], "value": 12, "label": "input voltage Vin (V)"}], "functions": [{"expr": "x*Vin", "label": "Vout = D x Vin"}]}
```

## Why it's efficient

Unlike a linear regulator, the buck never *drops* the excess voltage across a
resistive element - the switch is either on (tiny $R_{DS(on)}$ loss) or off, and
the inductor/capacitor store and release energy without dissipating it. Real
bucks hit 90-95%+; the losses are switching, conduction, and the diode (which
**synchronous** bucks replace with a MOSFET - Intermediate course).

```matlab
Vin = 12; D = 0.1;            % 12 V down to ~1.2 V (a CPU rail)
Vout = D*Vin;
```

```python
Vin, D = 12, 0.1              # 12 V -> ~1.2 V
Vout = D*Vin
```

> **Practical insight:** the buck is the default for stepping voltage **down**
> efficiently. Its cousins step **up** (boost) and invert (buck-boost) - all
> three are next. First, build a PWM averager yourself.

**Next:** generate PWM and recover its average.
