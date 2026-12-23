# Free-space propagation & the Friis equation

Once a wave leaves the antenna, **how much power reaches the receiver?** In free
space (no obstacles, line-of-sight) the answer is the **Friis transmission
equation** — the foundation of every link budget.

The received power:

$$ P_r = P_t \, G_t \, G_r \left(\frac{\lambda}{4\pi d}\right)^2 $$

where P_t is transmit power, G_t/G_r the antenna gains, λ the wavelength, and d the
distance. In **dB** (how engineers actually use it) it becomes a simple sum:

$$ P_r[\text{dBm}] = P_t + G_t + G_r - \text{FSPL} $$

with the **Free-Space Path Loss**:

$$ \text{FSPL[dB]} = 20\log_{10}\!\left(\frac{4\pi d}{\lambda}\right) = 20\log_{10} d + 20\log_{10} f + 32.45 $$

(d in km, f in MHz, for the last form). Two consequences everyone must internalize:

- **Power falls as 1/d²** (inverse-square law) → FSPL rises **20 dB per decade** of
  distance. **Doubling the distance loses 6 dB**; 10× distance loses 20 dB.
- **Higher frequency = more path loss** (for fixed antenna *gains*): FSPL ∝ f²
  because λ shrinks (the **λ²** in Friis). This is a key reason mmWave/5G needs
  high-gain beamforming — the raw path loss at 28 GHz is brutal. (Note: a fixed-
  *aperture* antenna actually gains with frequency, which partly offsets this — but
  for fixed gain, higher f means more loss.)

```plot
{"title": "Free-space path loss vs distance (2.4 GHz)", "xLabel": "distance (m)", "yLabel": "FSPL (dB)", "xRange": [1, 1000], "yRange": [0, 110], "functions": [{"expr": "20*log10(4*pi*x/0.125)", "label": "FSPL = 20·log10(4πd/λ)", "color": "#2563eb"}]}
```

**Why the inverse-square law?** A transmitter spreads its power over the surface of
an expanding sphere (area ∝ d²); a receive antenna captures a fixed slice, so the
fraction caught ∝ 1/d². The **antenna gains** focus more of that power toward the
receiver (and the receive antenna's **effective aperture** `A_e = Gλ²/4π` captures
more), which is why **gain directly buys range**: every dB of antenna gain is a dB
of link margin.

Friis is the **ideal** (free space, far field, matched, polarization-aligned, no
obstacles). Real links add obstacles, reflections, and fading (next course), but
Friis sets the **baseline** and is the first calculation in any wireless design.

The same link budget in **MATLAB** (run it in the MATLAB REPL):

```matlab
Pt = 20; Gt = 6; Gr = 6;            % dBm, dBi, dBi
f = 2.4e9; c = 3e8; lam = c/f;      % wavelength (m)
d = [1 10 100 1000 10000];          % distances (m)
FSPL = 20*log10(4*pi*d/lam);        % free-space path loss (dB)
Pr = Pt + Gt + Gr - FSPL;           % received power (dBm)
disp('distances (m):');  disp(d)
disp('FSPL (dB):');      disp(FSPL)
disp('Pr (dBm):');       disp(Pr)
```

You'll build the same Friis link budget in Python — runnable inline — next.
