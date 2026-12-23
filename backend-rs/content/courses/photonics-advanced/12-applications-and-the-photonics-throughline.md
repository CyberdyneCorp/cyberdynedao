# Applications and the photonics throughline

Every idea in this track converges on real systems that run the modern world.
This final lesson ties them together through where photonics actually lives.

## The photonic value chain

```mermaid
flowchart LR
  GEN["generate: LED / laser diode"] --> GUIDE["guide: fiber / waveguide"]
  GUIDE --> MOD["modulate: MZM / ring / coherent QAM"]
  MOD --> NET["network: WDM / ROADM / OTN"]
  NET --> DET["detect: PIN / APD / coherent + DSP"]
  DET --> USE["use: data, sensing, energy"]
```

## Where photonics powers the world today

| Domain | Photonics inside | Lessons it draws on |
|--------|------------------|---------------------|
| **Internet backbone** | DFB lasers, coherent QAM, DWDM, EDFAs, ROADMs | sources, coherent optics, networking |
| **Data centers / AI** | silicon-photonic transceivers, co-packaged optics | integrated photonics, modulation |
| **Lighting & displays** | LEDs, micro-LED, laser projectors | electroluminescence, color/bandgap |
| **Imaging & cameras** | photodiode arrays, infrared sensors | photodetectors, responsivity |
| **Autonomy** | LiDAR, time-of-flight sensors | lasers, emerging photonics |
| **Energy** | solar cells, MPPT, concentrators | photovoltaics, the IV curve |
| **Sensing & medicine** | fiber sensors, pulse oximeters, OCT, LASIK | optical sensing, lasers |
| **Security** | quantum key distribution | quantum photonics |

## A worked perspective: streaming a video

Tap play and your request crosses the planet on **light**: a DFB laser launches a
coherent QAM channel, one of ~80 DWDM colors on a fiber boosted by EDFAs every
~80 km, switched through ROADMs, dropped into a data center over silicon-photonic
links, where a coherent receiver and DSP recover the bits - all in milliseconds.
The screen you watch on is lit by **LEDs**, and the sensor that filmed it was an
array of **photodiodes**.

## The throughline

Light is a wave and a stream of photons; bend and trap it with refractive index
and total internal reflection; create it with electroluminescence and stimulated
emission; detect it with the photoelectric effect; carry data on its amplitude,
phase and color; amplify and switch it without ever leaving the optical domain;
and harvest it for power. The wavelengths and devices change with the application,
but the physics - $c = \lambda f$, $E = hf$, Snell, and gain above threshold -
never does.

```matlab
% A back-of-envelope capacity of one modern fiber:
channels = 96; rate_per_ch_Gbps = 400;
total_Tbps = channels*rate_per_ch_Gbps/1000;   % ~38 Tbps on one strand of glass
```

```python
channels, rate_per_ch_Gbps = 96, 400
total_Tbps = channels*rate_per_ch_Gbps/1000     # ~38 Tbps on one fiber
```

> **Real-world hook:** the device you are reading this on used photonics at every
> layer - the fiber that delivered it, the LEDs lighting the screen, and the
> photodiodes in its camera. Photonics is the quiet infrastructure of the digital
> age, and the next decade pushes it into computing itself.

**Next:** the final check.
