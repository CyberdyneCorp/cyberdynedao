
# Computational and AI methods in physiology

Modern physiology is increasingly **computational**. **Systems physiology** and
the **Physiome** project encode organs as ODE/PDE models — Hodgkin–Huxley
neurons, the **O'Hara–Rudy** cardiac myocyte, whole-heart electromechanics — and
solve them numerically. **PBPK** (physiologically based pharmacokinetic) models
chain compartments with organ blood flows to predict drug exposure and support
regulatory decisions. **Digital twins** personalise such models to a patient's
data.

**Machine learning** now reads physiological signals at scale: deep networks
detect arrhythmias and estimate ejection fraction from the **ECG**, score sleep
stages from EEG, and flag sepsis early from ICU time series. **Parameter
estimation** fits mechanistic models to data; **physics-informed neural
networks** blend the two. Validation against held-out data and calibration of
uncertainty remain essential before clinical use.

```mermaid
flowchart LR
  Data[Physiological signals + omics] --> Model[Mechanistic ODE/PDE model]
  Data --> ML[Machine learning model]
  Model --> DT[Digital twin]
  ML --> DT
  DT --> Clin[Prediction / decision support]
```

```plot
{"title": "Model fit error decreasing during parameter optimisation", "xLabel": "training iteration", "yLabel": "loss (relative)", "xRange": [0,10], "yRange": [0,1], "grid": true, "functions": [{"expr": "exp(-0.4*x)", "label": "loss decay", "color": "#16a34a"}]}
```

**Next:** prove your mastery of applied physiology.
