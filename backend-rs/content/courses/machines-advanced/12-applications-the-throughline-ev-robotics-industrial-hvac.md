# Applications & the throughline: EV, robotics, industrial & HVAC

Everything in this track converges in real products. The same chain -
**machine + inverter + control** - powers wildly different applications by
changing only the machine type, ratings, and control tuning.

## Electric vehicles

The flagship application. A **PMSM** (or sometimes induction motor, as in early
Teslas) driven by a **SiC inverter** under **FOC** with **field weakening**
delivers instant torque from zero rpm, high efficiency for range, and
**regenerative braking** to recover energy. The traction control loop runs the
exact Clarke/Park/PI recipe from this course at tens of kHz.

```plot
{"title": "EV traction: torque flat to base speed, then constant power (slide power)", "xLabel": "speed (krpm)", "yLabel": "torque (N.m)", "xRange": [0, 15], "yRange": [0, 350], "grid": true, "controls": [{"name": "Pk", "range": [80, 200], "value": 150, "label": "rated power (kW)"}], "functions": [{"expr": "min(300, Pk*9549/(x*1000 + 1))", "label": "torque envelope", "color": "#16a34a"}]}
```

Below base speed torque is flat (current-limited); above it, torque falls as
**1/speed** to hold constant power (voltage-limited) - the classic EV envelope.

## Robotics & servos

Robot joints use **PMSM/BLDC servos** with high-resolution encoders and FOC for
precise, fast, jerk-free torque. **Steppers** still drive cheap open-loop axes
(3D printers, small CNC). The control priority is **bandwidth and accuracy**, not
raw efficiency.

## Industrial drives

Pumps, fans, conveyors, compressors, mills - mostly **induction motors** on
**VFDs**. Simple loads run **V/f**; demanding ones (cranes, extruders, paper
mills) use **vector control**. The payoff is energy: variable-speed pumps and fans
replace wasteful valves and dampers.

## HVAC & appliances

Heat-pump and AC compressors, blowers, and circulation pumps increasingly use
**sensorless FOC PMSM** drives for quiet, efficient, variable-capacity operation -
the reason modern inverter ACs sip power compared with old on/off units.

```mermaid
flowchart LR
  SRC["DC bus / battery / grid"] --> INV["inverter (PWM)"]
  CTRL["control: V/f or FOC + observer"] --> INV
  INV --> MACH["machine: DC / induction / PMSM / BLDC / stepper"]
  MACH --> LOAD["EV wheel / robot joint / pump / compressor"]
  MACH --> FB["feedback / estimator"] --> CTRL
```

## The throughline

A magnetic circuit converts current into torque (Basics); arrange it as a rotating
field and you get rugged induction and high-density synchronous machines
(Intermediate); wrap it in an inverter and Clarke/Park/PI control and you can
command torque precisely, weaken the field for speed, run sensorless, and recover
braking energy (Advanced). **Model it** (MATLAB/Python), respect the **thermal
limits**, and the same handful of equations - Faraday, the torque law, and the d-q
transform - scale from a 5 W fan to a 10 MW ship propulsion drive.

> **Real-world insight:** electric machines and their drives consume roughly
> **45% of the world's electricity**. Even a one-point efficiency gain - better
> control, variable speed instead of throttling - is a planetary-scale energy
> saving. That is why this field is booming.

**Next:** the final check.
