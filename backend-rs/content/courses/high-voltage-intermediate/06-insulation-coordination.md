# Insulation coordination

**Insulation coordination** is choosing equipment withstand levels and protective
devices so that, when an overvoltage hits, **insulation survives and the cheap,
replaceable protector acts first**. The key rated level is the **BIL** (Basic
Insulation Level) — the lightning-impulse voltage the equipment must withstand.

The principle is a **protective margin**: the surge arrester's **protective
level** must sit safely *below* the equipment's withstand, with the difference
absorbing measurement error, ageing and distance effects:

$$\text{margin} = \frac{\text{equipment withstand (BIL)}}{\text{arrester protective level}} - 1.$$

A clean way to see it is a "staircase": each insulation level must be higher than
the protection guarding it.

```mermaid
flowchart TB
  SURGE["incoming overvoltage"] --> ARR["surge arrester (protective level)"]
  ARR -->|clamps below BIL| TX["transformer (BIL withstand)"]
  ARR -->|coordinated| BUS["busbar / GIS insulation"]
  TX --> SAFE["insulation survives"]
```

Coordination is **statistical**: overvoltage magnitudes and insulation strength
both scatter, so standards express it as an acceptable **risk of failure** rather
than an absolute. Get the margins right and a substation rides out decades of
surges; get them wrong and either the arresters wear out fast or the transformer
fails.

**Next:** where those overvoltages come from.
