# Monte Carlo & statistics from scratch — no libraries.

# A tiny linear-congruential generator for repeatable 'random' numbers in [0, 1).
seed = 12345
rnd = []
for i in range(40000):
    seed = (1103515245 * seed + 12345) % 2147483648
    rnd.append(seed / 2147483648.0)

# 1) ESTIMATE pi: throw darts in a unit square; fraction inside the quarter circle * 4.
inside = 0
trials = 20000
for i in range(trials):
    xr = rnd[2 * i]
    yr = rnd[2 * i + 1]
    if xr * xr + yr * yr <= 1.0:
        inside = inside + 1
print("Monte-Carlo pi ~", round(4.0 * inside / trials, 4), "(true 3.1416)")

# 2) MEAN and VARIANCE of the uniform draws (expect mean 0.5, variance 1/12 = 0.0833).
total = 0.0
for i in range(trials):
    total = total + rnd[i]
mean = total / trials
sqsum = 0.0
for i in range(trials):
    d = rnd[i] - mean
    sqsum = sqsum + d * d
var = sqsum / trials
print("sample mean ~", round(mean, 4), " variance ~", round(var, 4), "(uniform: 0.5, 0.0833)")

# 3) BAYES update: prior Beta(1,1); after H heads and T tails the posterior mean is
#    (1 + H) / (2 + H + T).
heads = 7
tails = 3
postmean = (1.0 + heads) / (2.0 + heads + tails)
print("after", heads, "heads,", tails, "tails -> P(heads) estimate =", round(postmean, 3))

# Try it:
#   - Raise trials: the pi error shrinks like 1/sqrt(trials) (the CLT in action).
#   - Change heads/tails and watch the estimate move away from the 0.5 prior.
