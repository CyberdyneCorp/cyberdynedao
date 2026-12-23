# Statistical inference by simulation — the bootstrap, no libraries.

# A linear-congruential generator for repeatable 'random' numbers in [0, 1).
seed = 2024
rnd = []
for i in range(80000):
    seed = (1103515245 * seed + 12345) % 2147483648
    rnd.append(seed / 2147483648.0)

# A small sample of measurements (e.g. response times in ms).
data = [4.1, 5.2, 3.8, 6.0, 4.7, 5.5, 4.9, 6.3, 5.1, 4.4]
n = 10

total = 0.0
for v in data:
    total = total + v
mean = total / n
print("sample mean =", round(mean, 3))

# BOOTSTRAP: resample WITH REPLACEMENT B times, recompute the mean each time.
B = 3000
means = []
pos = 0
for b in range(B):
    s = 0.0
    for k in range(n):
        idx = int(rnd[pos] * n)
        if idx >= n:
            idx = n - 1
        s = s + data[idx]
        pos = pos + 1
    means.append(s / n)

# The spread of the bootstrap means estimates the standard error; a 95% interval
# is roughly mean +/- 1.96 * SE  (no formula for SE was needed!).
bm = 0.0
for v in means:
    bm = bm + v
bm = bm / B
bv = 0.0
for v in means:
    d = v - bm
    bv = bv + d * d
se = (bv / B) ** 0.5
print("bootstrap standard error =", round(se, 4))
print("95% bootstrap CI for the mean: [", round(bm - 1.96 * se, 3), ",", round(bm + 1.96 * se, 3), "]")

# Try it:
#   - Raise B for a smoother estimate; the interval itself barely moves.
#   - Add more data points: the interval shrinks like 1/sqrt(n).
