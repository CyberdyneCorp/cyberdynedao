# Induction motors: slip, torque-speed & starting

The **three-phase induction motor** is the most common motor on Earth - pumps,
fans, conveyors, compressors, machine tools. Its rotating stator field induces
current in a rotor that has **no electrical connection** (the rugged
"squirrel-cage"), and that induced current produces torque.

## Slip: the rotor always lags

For the field to induce rotor current, the rotor must turn **slower** than the
synchronous speed $n_s$. The fractional lag is the **slip**:

$$s = \frac{n_s - n}{n_s}.$$

At standstill $s = 1$; near no-load $s \approx 0$ (a few percent). The rotor
frequency is $s f$, so a barely-loaded motor induces almost nothing - exactly
enough current to make exactly the torque the load demands.

## The torque-speed curve

The famous induction torque-speed curve rises from the **locked-rotor** (starting)
torque, climbs to a **breakdown (pullout) torque**, then drops steeply to zero at
synchronous speed. The motor runs on that steep right-hand part. Slide the rotor
resistance and watch the peak slide toward standstill (the basis of wound-rotor
starting):

```plot
{"title": "Induction torque-speed (Kloss): rotor resistance shifts the peak (slide R2)", "xLabel": "slip s (1 = standstill, 0 = sync)", "yLabel": "torque (p.u.)", "xRange": [0.01, 1], "yRange": [0, 2.4], "grid": true, "controls": [{"name": "R2", "range": [0.1, 1], "value": 0.2, "label": "rotor resistance R2 (relative)"}], "functions": [{"expr": "2/((x/R2) + (R2/x))", "label": "T(s), peak at s = R2"}]}
```

The peak torque magnitude is fixed but its **location** is $s \approx R_2/X_2$ -
more rotor resistance moves the breakdown point toward starting (high starting
torque) at the cost of efficiency when running.

## The per-phase equivalent circuit

```mermaid
flowchart LR
  V1["V1 (phase)"] --> R1["R1 + jX1 (stator)"]
  R1 --> MAG["jXm (magnetizing)"]
  R1 --> R2["R2/s + jX2 (rotor, referred)"]
  R2 --> MECH["R2(1-s)/s = mechanical power"]
```

The slip appears as the term $R_2/s$: at standstill it is small (huge current,
low power factor); near sync it is large (the rotor looks like a high resistance).

## Starting: taming the inrush

At $s = 1$ a motor drawing direct line voltage pulls **5-7x** its rated current.
Methods to limit it: **star-delta** starting, **autotransformer** start, **soft
starters** (phase-controlled SCRs), and best of all a **variable-frequency
drive** (the Advanced course) that starts at low frequency and low current.

```matlab
ns = 1500; n = 1455;
s = (ns - n)/ns;                 % 0.03 -> 3% slip
fr = s*50;                       % rotor electrical frequency = 1.5 Hz
```

```python
ns, n = 1500, 1455
s = (ns - n)/ns                  # 0.03 -> 3% slip
fr = s*50                        # rotor electrical frequency = 1.5 Hz
```

> **Real-world insight:** a fully loaded industrial induction motor runs at only
> ~2-4% slip, so its speed is nearly constant - which is why for decades "motor =
> fixed speed" and you threw away energy throttling the pump with a valve instead.

**Next:** the motor that locks to the field - synchronous & PMSM.
