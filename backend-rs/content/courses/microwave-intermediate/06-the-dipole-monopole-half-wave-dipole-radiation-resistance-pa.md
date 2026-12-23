# The dipole & monopole: half-wave dipole, radiation resistance & pattern

The **half-wave dipole** is the reference antenna of all of RF: a straight
conductor about $\lambda/2$ long, fed in the middle. Almost every antenna spec is
quoted relative to it (**dBd**) or to isotropic (**dBi**), with
$0\,\text{dBd} = 2.15\,\text{dBi}$.

## Why half a wavelength?

At $\lambda/2$ the current distribution forms a half-sine standing wave - maximum
in the middle (where it is fed), zero at the tips. This length puts the feedpoint
**resistance** near a convenient value and the reactance near zero (resonant), so
it is easy to match.

## Radiation resistance

The power an antenna radiates looks, to the feed, like a resistance - the
**radiation resistance** $R_r$. For a half-wave dipole $R_r \approx 73$ ohm
(close to 50 or 75 ohm coax, hence its popularity). The fields drop the input
reactance to ~0 at resonance; trimming length tunes it. Input resistance vs
length (electrical):

```plot
{"title": "Dipole input resistance vs length (resonance near 0.48 lambda)", "xLabel": "dipole length / lambda", "yLabel": "input resistance (ohm)", "xRange": [0.3, 0.7], "yRange": [0, 200], "grid": true, "controls": [{"name": "Rr", "range": [60, 90], "value": 73, "label": "resonant Rr (ohm)"}], "functions": [{"expr": "Rr*(1 + 9*(x - 0.48)*(x - 0.48))", "label": "approx R_in"}]}
```

## The pattern: the classic doughnut

A dipole radiates best **broadside** (perpendicular to the wire) and not at all
off its ends - a doughnut-shaped pattern. The normalized field is

$$F(\theta) = \frac{\cos\!\left(\tfrac{\pi}{2}\cos\theta\right)}{\sin\theta}.$$

Its HPBW is about 78 degrees and gain ~2.15 dBi. The pattern cross-section
(field vs angle) - press Play to sweep a marker around the lobe:

```plot
{"title": "Half-wave dipole pattern cross-section (marker sweeps the lobe)", "xLabel": "x", "yLabel": "y", "xRange": [-1.2, 1.2], "yRange": [-1.2, 1.2], "grid": true, "animate": {"param": "t", "range": [0.01, 3.13], "label": "angle theta"}, "parametric": [{"x": "(cos(1.5708*cos(t))/sin(t))*sin(t)", "y": "(cos(1.5708*cos(t))/sin(t))*cos(t)", "range": [0.01, 3.13], "label": "upper lobe", "color": "#2563eb"}], "points": [{"xExpr": "(cos(1.5708*cos(t))/sin(t))*sin(t)", "yExpr": "(cos(1.5708*cos(t))/sin(t))*cos(t)", "label": "now", "color": "#dc2626", "size": 7, "trail": true}]}
```

## The monopole: half a dipole over a ground plane

Stand a $\lambda/4$ rod on a conducting **ground plane** and the plane's image
makes it behave like a full dipole, but radiating into the upper half-space only.
Its radiation resistance is **half** the dipole's (~36 ohm), and gain is ~3 dB
higher in the upper hemisphere. Car whip antennas, AM broadcast towers, and the
ground-plane "rubber duck" are all monopoles.

```mermaid
flowchart TB
  FEED["coax feed"] --> ROD["lambda/4 rod"]
  GND["ground plane"] --> IMG["image makes it look like a dipole"]
```

## Real applications

- **FM/TV reception**, ham radio, and countless reference antennas use dipoles.
- **Monopoles**: car radios, AM towers (the tower *is* the antenna), and base
  whips.

```matlab
c = 3e8; f = 100e6;                % FM broadcast
lambda = c/f;                      % 3 m
L_dipole = 0.48*lambda;            % ~1.44 m (trimmed half-wave)
Rr = 73;                           % radiation resistance (ohm)
```

```python
c, f = 3e8, 100e6                  # FM broadcast
lam = c/f                          # 3 m
L_dipole = 0.48*lam                # ~1.44 m
Rr = 73                            # radiation resistance (ohm)
```

> **Practical insight:** a real dipole is trimmed slightly **shorter** than
> $\lambda/2$ (about $0.48\lambda$) to cancel the small inductive reactance and
> hit pure resonance. Wire diameter and nearby objects shift this too.

**Next:** how much of that signal arrives - the Friis link budget.
