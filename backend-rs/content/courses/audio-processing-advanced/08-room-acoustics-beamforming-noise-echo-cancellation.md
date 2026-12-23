# Room acoustics, beamforming & noise/echo cancellation

Real microphones live in **rooms**, with reflections, noise and other talkers.
Three problems and their fixes:

**Room acoustics.** A room adds reflections described by its **impulse response**;
the sound reaching the mic is the speech **convolved** with that response (the
**reverberation** of the Intermediate track). Long **RT60** smears speech and hurts
recognition; **dereverberation** tries to invert it.

**Beamforming.** With a **microphone array** you can listen *directionally*. Sound
from the target arrives at each mic at slightly different times; delay each
channel to realign that direction and sum — signals from the target add up while
off-axis noise partly cancels. The array's **directivity pattern** has a main lobe
steered at the talker; steer it:

```plot
{"title": "Beamformer directivity: a steerable main lobe", "xLabel": "angle (rel.)", "yLabel": "array gain", "xRange": [-5, 5], "yRange": [0, 1.2], "controls": [{"name": "th", "range": [-3, 3], "value": 0, "label": "steering angle"}], "functions": [{"expr": "exp(-2*(x-th)^2)", "label": "beam (gain vs angle)", "color": "#2563eb"}], "points": [{"xExpr": "th", "y": 1, "label": "steered toward talker", "color": "#dc2626", "size": 7}]}
```

**Echo & noise cancellation.** In a speakerphone, the mic re-captures the far-end
voice from the loudspeaker — an **echo**. **Acoustic echo cancellation (AEC)** uses
an **adaptive filter** (LMS/NLMS) that models the echo path and subtracts a
predicted echo, since the reference (what was played) is known. **Adaptive noise
cancellation** likewise subtracts an estimate of correlated noise. These run in
every hands-free call, smart speaker and conferencing system.

**Next:** how deep learning is rewriting all of this.
