# Adaptive echo cancellation

In hands-free calling, your loudspeaker plays the *far-end* speech and your
microphone picks it back up after bouncing around the room — the far end hears
themselves a fraction of a second later. **Acoustic echo cancellation (AEC)** kills
this without muting anyone.

**The setup.** We *know* the loudspeaker signal $x[n]$ (it is the far-end signal
we are playing). The room turns it into an echo via an unknown impulse response
$h[n]$ — the **echo path**. The mic captures echo + near-end speech:

$$d[n] = \underbrace{(h * x)[n]}_{\text{echo}} + \underbrace{s[n]}_{\text{near-end speech}} + \text{noise}.$$

An adaptive filter $\hat{h}[n]$, driven by the known $x[n]$, **models the echo
path** and synthesises an echo replica $y[n]=\hat h^\mathsf{T}\mathbf{x}[n]$. Subtract:
$e[n]=d[n]-y[n]\to s[n]$. This is **system identification** — the filter literally
estimates the room's response.

**What makes AEC hard:**

- **Long echo paths.** A reverberant room is hundreds of milliseconds — at 16 kHz
  that is thousands of taps. Hence frequency-domain / block NLMS for efficiency.
- **Double-talk.** When the near-end speaks ($s[n]\neq 0$) *while* echo is present,
  the near-end speech looks like a huge error and corrupts the weights. A
  **double-talk detector (DTD)** freezes adaptation during double-talk.
- **Time variation.** Someone moves, a door closes — the echo path shifts and the
  filter must re-track. NLMS handles the changing input power.
- **Residual echo.** A nonlinear **post-filter / residual echo suppressor** mops up
  what the linear filter cannot model (loudspeaker nonlinearity).

NLMS with a robust DTD is the standard recipe; the same architecture handles
**line echo** in the telephone network (the echo path is the 2-to-4-wire hybrid).

**Next:** invert the channel instead of modelling it — equalization.
