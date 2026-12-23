# Information theory from scratch — entropy, KL, cross-entropy (no libraries).

# Probabilities of 4 symbols (a dyadic source: A is common, C and D are rare).
probs = [0.5, 0.25, 0.125, 0.125]

# We need log2. Compute ln(x) with the atanh series, then divide by ln(2).
# (Inlined in the loop so there are no helper functions.)
LN2 = 0.6931471805599453

# ENTROPY  H(p) = -sum p*log2(p)
H = 0.0
for p in probs:
    y = (p - 1.0) / (p + 1.0)
    ssum = 0.0
    pw = y
    k = 0
    while k < 200:
        ssum = ssum + pw / (2 * k + 1)
        pw = pw * y * y
        k = k + 1
    log2p = 2.0 * ssum / LN2
    H = H - p * log2p
print("entropy H(p)        =", round(H, 4), "bits   (this source = 1.75)")

# Compare to a uniform model q = 1/4 each.  log2(1/4) = -2 exactly, so:
#   cross-entropy H(p,q) = -sum p*log2(q) = 2 bits   (cost of the uniform code)
#   KL(p || q) = H(p,q) - H(p) = wasted bits from using the wrong model
CE = 2.0
KL = CE - H
print("cross-entropy H(p,q)=", round(CE, 4), "bits   (uniform code = log2 4)")
print("KL(p || uniform)    =", round(KL, 4), "bits   (bits wasted by the wrong model)")

# Try it:
#   - Make probs uniform [0.25, 0.25, 0.25, 0.25]: H hits its max (2 bits), KL -> 0.
#   - Skew probs further (e.g. 0.7, 0.1, 0.1, 0.1): H drops -> more compressible.
