# If you sample a signal slower than 2x its frequency (Nyquist), it ALIASES —
# appearing as a false, lower frequency. This is why scope sample rate matters.
# Compute the aliased frequency for various sample rates. Uses numpy.

import numpy as np

def alias_freq(f_signal, f_sample):
    # The apparent frequency after sampling: fold f_signal about multiples of fs.
    f = f_signal % f_sample
    if f > f_sample / 2.0:
        f = f_sample - f          # fold back below Nyquist
    return f

f_signal = 90e6        # a 90 MHz signal
print("true signal frequency: %.0f MHz" % (f_signal / 1e6))
print("sample rate(MS/s)   Nyquist(MHz)   apparent freq(MHz)   verdict")
for fs_msps in [500, 250, 200, 100, 50]:
    fs = fs_msps * 1e6
    nyq = fs / 2e6
    app = alias_freq(f_signal, fs) / 1e6
    aliased = abs(app - f_signal / 1e6) > 0.01
    print("  %-16d   %-12.0f   %-18.1f   %s" % (fs_msps, nyq, app, "ALIASED (false!)" if aliased else "ok"))

print()
print("Below 180 MS/s (2x90) the 90 MHz signal aliases to a bogus lower frequency.")
print("Always sample >> 2x the highest frequency; a bandwidth-limit filter prevents")
print("out-of-band signals from aliasing into your measurement.")
