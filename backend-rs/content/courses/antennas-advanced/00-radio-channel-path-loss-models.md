# Radio channel & path-loss models

Friis gives free-space loss, but real deployments need models that capture
**clutter, terrain, and environment**. Engineers use a hierarchy of **path-loss
models** — from simple and general to detailed and site-specific — to predict
coverage and plan networks.

**The log-distance model** — the workhorse generalization of Friis:

$$ PL(d) = PL(d_0) + 10\,n\,\log_{10}\!\left(\frac{d}{d_0}\right) + X_\sigma $$

- **n — the path-loss exponent** — captures the environment: **n = 2** free space,
  **2.7–3.5** urban, **3–5** shadowed/indoor, **4–6** dense obstruction, and even
  **< 2** in waveguide-like corridors/tunnels. This single number is the most
  important channel descriptor.
- **X_σ — log-normal shadowing** — a Gaussian (in dB) random term (σ ≈ 4–12 dB)
  modeling blockage variability; you add a **fade margin** (~σ to 2σ) for the
  desired coverage reliability.

**Empirical models** (fit to measurement campaigns) for specific scenarios:

- **Okumura-Hata** — classic cellular (150 MHz–1.5 GHz), urban/suburban/rural,
  using frequency, distance, antenna heights. **COST-231 Hata** extends it to
  2 GHz.
- **COST-231 Walfisch-Ikegami** — urban, using building heights/spacing/street
  width.
- **Indoor models** — log-distance plus **wall/floor penetration losses** (each wall
  adds a few dB; floors more).
- **3GPP / ITU models** — modern standardized models for cellular (UMa/UMi/RMa) and
  **mmWave**, including LOS/NLOS probabilities — used to design and simulate 5G.

**Ray-tracing** goes site-specific: given a 3D map, it computes reflections/
diffractions/scattering deterministically for accurate (but compute-heavy) coverage
prediction — increasingly used for mmWave and dense urban planning.

The engineering reality: **pick the model that matches your scenario and accuracy
need.** Quick coverage estimate → log-distance with a typical n. Cellular planning
→ Hata/COST/3GPP. mmWave or a specific building → ray-tracing or measurement.
Every model ultimately answers the link-budget question — **what's the path loss,
and what fade margin do I need?** — so the receiver gets enough signal at the
target reliability.

Log-distance path loss in **MATLAB** (for the MATLAB REPL):

```matlab
PL_d0 = 40; d0 = 1; n = 3.2; sigma = 8;   % urban exponent, shadowing std (dB)
d = [50 100 200 500];
PL = PL_d0 + 10*n*log10(d/d0);            % mean path loss (dB)
budget = PL + 2*sigma;                     % add ~2-sigma fade margin
disp('distances (m):');           disp(d)
disp('mean path loss (dB):');     disp(PL)
disp('with 2-sigma margin (dB):'); disp(budget)
```

You'll compute the same log-distance loss with shadowing in Python next.
