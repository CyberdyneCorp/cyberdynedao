# Averaging N independent readings reduces RANDOM noise by sqrt(N): the SNR
# improves by 10*log10(N) dB. (It does NOTHING for systematic bias.) Demonstrate
# the sqrt(N) law and the dB improvement. Uses numpy.

import numpy as np

true_value = 1.000        # the real signal level (V)
noise_sigma = 0.050       # random noise std on a single reading (V)
bias = 0.010              # a SYSTEMATIC offset the instrument has (V)

# Deterministic pseudo-noise (no RNG in the sandbox): a mix of sinusoids, ~unit std.
m = 4096
base = (np.sin(np.arange(m) * 1.1) + np.sin(np.arange(m) * 2.7 + 1.0)
        + np.sin(np.arange(m) * 0.37 + 2.0))
base = base / float(np.std(base))            # normalise to std 1
readings = true_value + bias + noise_sigma * base

print("single-reading noise std = %.3f V, systematic bias = %.3f V" % (noise_sigma, bias))
print("  N      mean        noise std of mean   SNR improvement")
for n in [1, 4, 16, 64, 256, 1024]:
    chunk = readings[:n]
    mean = float(np.mean(chunk))
    # std of the MEAN of n readings ~ sigma/sqrt(n)
    std_of_mean = noise_sigma / float(np.sqrt(n))
    improvement_db = 10.0 * float(np.log10(n))
    print("  %-5d  %.4f V    %.4f V            +%.1f dB" % (n, mean, std_of_mean, improvement_db))

print()
print("noise falls as 1/sqrt(N) (e.g. 256x readings -> 16x less noise, +24 dB SNR).")
print("BUT the %.3f V bias never averages away -> only CALIBRATION removes it." % bias)
