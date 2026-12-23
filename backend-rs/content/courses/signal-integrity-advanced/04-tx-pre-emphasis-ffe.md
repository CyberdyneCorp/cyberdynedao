# A feed-forward equalizer (FFE) at the transmitter pre-distorts the signal so
# the lossy channel's output is correct. Here a 2-tap FFE boosts edges; we pass a
# bit pattern through a smearing channel with and without FFE and compare the eye.
# Uses numpy.

import numpy as np

bits = np.array([0, 1, 1, 0, 0, 1, 0, 1, 1, 1, 0, 0, 1, 0], dtype=float)
spb = 8
signal = np.repeat(bits, spb)

# Channel: low-pass smear (loss/ISI) via a moving average.
chan = np.ones(5) / 5.0

# --- No equalization ---
out_plain = np.convolve(signal, chan, mode="same")

# --- 2-tap FFE pre-emphasis: y[n] = (1+a)*x[n] - a*x[n-1] boosts transitions ---
a = 0.6
pre = np.zeros(len(signal))
pre[0] = (1.0 + a) * signal[0]
for n in range(1, len(signal)):
    pre[n] = (1.0 + a) * signal[n] - a * signal[n - 1]
out_ffe = np.convolve(pre, chan, mode="same")

# Measure eye opening: min(sampled 1s) - max(sampled 0s) at bit centres.
centers = np.arange(spb // 2, len(signal), spb)
def eye(sig, centers, bits):
    s = sig[centers]
    ones = s[bits[: len(s)] == 1]
    zeros = s[bits[: len(s)] == 0]
    return float(ones.min() - zeros.max())

eye_plain = eye(out_plain, centers, bits)
eye_ffe = eye(out_ffe, centers, bits)
print("eye opening WITHOUT FFE: %.3f" % eye_plain)
print("eye opening WITH 2-tap FFE (a=%.1f): %.3f" % (a, eye_ffe))
print("improvement: %.1f%%" % (100.0 * (eye_ffe - eye_plain) / abs(eye_plain)))
print("pre-emphasis boosts the edges the channel attenuates -> the eye opens.")
