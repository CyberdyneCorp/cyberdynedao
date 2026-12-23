
# Cardiac output and the pressure–volume loop

**Cardiac output (CO)** is the volume of blood the heart ejects per minute:

$$CO = HR \times SV$$

where $HR$ is heart rate and $SV$ is **stroke volume** (end-diastolic minus
end-systolic volume). SV is set by three factors: **preload** (filling, via the
**Frank–Starling** mechanism — greater stretch yields greater force),
**afterload** (the pressure the ventricle must overcome), and **contractility**
(intrinsic strength, raised by sympathetic/β₁ stimulation).

The cardiac cycle is captured by the **pressure–volume (PV) loop**: isovolumetric
contraction, ejection, isovolumetric relaxation, and filling. The area inside is
**stroke work**; the slope of the end-systolic pressure–volume relationship
indexes contractility. The autonomic nervous system tunes all of this beat to
beat.

```mermaid
flowchart LR
  P[Preload / Frank-Starling] --> SV[Stroke volume]
  A[Afterload] --> SV
  C[Contractility] --> SV
  SV --> CO[Cardiac output]
  HR[Heart rate] --> CO
```

```plot
{"title": "Frank-Starling: stroke volume vs preload", "xLabel": "end-diastolic volume (preload)", "yLabel": "stroke volume", "xRange": [0,10], "yRange": [0,8], "grid": true, "functions": [{"expr": "8*x/(2+x)", "label": "Starling curve", "color": "#2563eb"}]}
```

**Next:** blood pressure and vascular haemodynamics.
