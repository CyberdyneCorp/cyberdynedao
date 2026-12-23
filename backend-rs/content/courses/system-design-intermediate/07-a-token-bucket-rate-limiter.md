# Rate limiting protects a service from overload and abuse. The token-bucket
# algorithm refills tokens at a steady rate up to a capacity; each request
# spends a token, and is denied when the bucket is empty. Pure arithmetic.

capacity = 5.0          # bucket holds at most 5 tokens (burst size)
refill_rate = 2.0       # tokens added per second (steady allowed rate)

tokens = capacity       # start full
last_t = 0.0

# Simulated request arrival times (seconds). A burst at the start, then a gap.
arrivals = [0.0, 0.1, 0.2, 0.3, 0.4, 0.5, 0.6, 2.5, 2.6, 5.0]

allowed = 0
denied = 0
for t in arrivals:
    # Refill for the time elapsed since the last request (capped at capacity).
    elapsed = t - last_t
    tokens = min(capacity, tokens + elapsed * refill_rate)
    last_t = t
    if tokens >= 1.0:
        tokens = tokens - 1.0
        allowed = allowed + 1
        print("t=", t, "s  ALLOW  (tokens left", round(tokens, 2), ")")
    else:
        denied = denied + 1
        print("t=", t, "s  DENY   (tokens left", round(tokens, 2), ")")

print("allowed:", allowed, " denied:", denied)
# The initial burst drains the bucket (allowed up to capacity), then requests
# are throttled to ~refill_rate until tokens build back up during the idle gap.
