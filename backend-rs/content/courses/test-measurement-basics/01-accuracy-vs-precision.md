# Accuracy = closeness to truth (bias); precision = repeatability (scatter).
# They are independent, and the cures differ: calibration fixes bias, averaging
# reduces scatter. Quantify both for a set of readings. Uses numpy.

import numpy as np

true_value = 5.000     # the real voltage (V)

# Two instruments measuring the same 5.000 V source, 8 readings each.
inst_a = np.array([5.21, 5.19, 5.20, 5.22, 5.18, 5.21, 5.20, 5.19])   # tight but offset
inst_b = np.array([4.97, 5.06, 4.92, 5.10, 4.95, 5.08, 4.90, 5.02])   # centred but scattered

for name, data in [("Instrument A", inst_a), ("Instrument B", inst_b)]:
    mean = float(np.mean(data))
    std = float(np.std(data, ddof=1))
    bias = mean - true_value                    # systematic error (accuracy)
    print(name)
    print("  mean = %.3f V   std (precision) = %.3f V" % (mean, std))
    print("  bias (accuracy) = %+.3f V   = %+.2f%%" % (bias, 100 * bias / true_value))
    print("  -> %s accuracy, %s precision" % (
        "poor" if abs(bias) > 0.05 else "good",
        "high" if std < 0.03 else "low"))
    print()

print("Instrument A: precise but biased -> CALIBRATE it (subtract the +0.20 V offset).")
print("Instrument B: accurate on average but noisy -> AVERAGE more readings.")
print("averaging A does NOT remove its bias; calibrating B does NOT reduce its scatter.")
