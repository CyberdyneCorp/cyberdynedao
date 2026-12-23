# Signals in pure Python: build a noisy periodic signal, filter it, find its period.

P = 8                 # true period (samples)
N = 64
sig = []
for i in range(N):
    phase = i % P
    tri = phase if phase <= P / 2 else P - phase     # a triangle wave of period P
    noise = ((i * 37 + 11) % 7 - 3) * 0.2            # small, repeatable wiggle
    sig.append(tri + noise)

# Center the signal (subtract its mean) for the period analysis below.
total = 0.0
for i in range(N):
    total = total + sig[i]
mean = total / N
cen = []
for i in range(N):
    cen.append(sig[i] - mean)

# 1) MOVING-AVERAGE low-pass filter (window 3): convolution with [1/3, 1/3, 1/3].
smooth = []
for i in range(N):
    lo = i - 1 if i - 1 >= 0 else 0
    hi = i + 1 if i + 1 < N else N - 1
    smooth.append((sig[lo] + sig[i] + sig[hi]) / 3.0)

roughraw = 0.0
roughsmooth = 0.0
for i in range(1, N):
    roughraw = roughraw + abs(sig[i] - sig[i - 1])
    roughsmooth = roughsmooth + abs(smooth[i] - smooth[i - 1])
print("roughness   raw:", round(roughraw, 2), "  smoothed:", round(roughsmooth, 2))

# 2) FIND THE PERIOD (a tiny pitch detector) via the average squared difference.
#    The lag that best matches the signal to a shifted copy of itself IS the period.
bestlag = 2
bestd = 1.0e18
for lag in range(2, 24):
    d = 0.0
    cnt = 0
    for i in range(N - lag):
        diff = cen[i] - cen[i + lag]
        d = d + diff * diff
        cnt = cnt + 1
    d = d / cnt
    if d < bestd:
        bestd = d
        bestlag = lag
print("detected period (samples):", bestlag, " (true period =", P, ")")

# Try it:
#   - Change P and watch the detected period follow it.
#   - Raise the noise scale; the moving average still recovers the trend.
#   - Widen the filter window (i-2 .. i+2) for stronger smoothing.
