# Simulate a noisy button being debounced, and a PWM output whose duty cycle
# steps up each clean press. Watch the raw chatter get rejected and the PWM
# average climb. Pure numpy + matplotlib, no hardware needed.
import numpy as np
import matplotlib.pyplot as plt

fs = 1000                       # 1 kHz sampling tick (1 ms per sample)
T = 0.6                         # 600 ms of simulation
t = np.arange(0, T, 1/fs)
n = len(t)

# --- 1. Build a noisy (bouncing) raw button signal: three real presses,
#        each surrounded by a few ms of chatter. ---
rng = np.random.default_rng(7)
raw = np.zeros(n, dtype=int)
press_windows = [(0.10, 0.25), (0.30, 0.42), (0.48, 0.58)]
for (a, b) in press_windows:
    idx = (t >= a) & (t < b)
    raw[idx] = 1
# inject bounce: random flips only in the 8 ms right after each edge
for (a, b) in press_windows:
    edge = (t >= a) & (t < a + 0.008)
    raw[edge] = rng.integers(0, 2, size=int(edge.sum()))

# --- 2. Debounce: accept a new level only after STABLE consecutive samples. ---
STABLE = 15                     # 15 ms of stability required
debounced = np.zeros(n, dtype=int)
state = 0
last = raw[0]
count = 0
for k in range(n):
    if raw[k] == last:
        count += 1
    else:
        count = 0
        last = raw[k]
    if count >= STABLE:
        state = raw[k]
    debounced[k] = state

# --- 3. Count clean rising edges; each press bumps PWM duty by 25%. ---
rising = (debounced[1:] == 1) & (debounced[:-1] == 0)
duty = np.zeros(n)
d = 0.0
for k in range(1, n):
    if rising[k - 1]:
        d = min(1.0, d + 0.25)
    duty[k] = d

# --- 4. Synthesize a 50 Hz PWM carrier modulated by the duty schedule. ---
carrier_phase = (t * 50.0) % 1.0
pwm = (carrier_phase < duty).astype(float)
presses = int(rising.sum())

fig, ax = plt.subplots(3, 1, figsize=(8, 6), sharex=True)
ax[0].plot(t * 1000, raw, color="#94a3b8")
ax[0].set_ylabel("raw"); ax[0].set_title(f"Raw bouncing input ({presses} clean presses detected)")
ax[1].plot(t * 1000, debounced, color="#2563eb", lw=2)
ax[1].set_ylabel("debounced")
ax[2].plot(t * 1000, pwm, color="#dc2626", lw=1)
ax[2].plot(t * 1000, duty, color="#16a34a", lw=2, label="duty (average)")
ax[2].set_ylabel("PWM"); ax[2].set_xlabel("time (ms)"); ax[2].legend(loc="upper left")
for a in ax:
    a.grid(True); a.set_ylim(-0.2, 1.3)
plt.tight_layout(); plt.show()

print(f"clean presses detected: {presses}  (expected 3)")
print(f"final PWM duty cycle: {duty[-1] * 100:.0f}%")

# Try it yourself:
#   1. Lower STABLE to 3: bounce leaks through and you over-count presses.
#   2. Change the +0.25 step to +0.10 for a finer brightness ramp.
