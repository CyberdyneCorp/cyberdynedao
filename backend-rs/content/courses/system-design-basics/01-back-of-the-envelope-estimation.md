# Back-of-the-envelope estimation

Good design decisions rest on **rough numbers**, computed in your head in
seconds. You don't need precision — you need the **order of magnitude**: is this
1 server or 1,000? Megabytes or petabytes?

**Powers of two & ten** (memorise these):

```
2^10 ≈ 10^3   = thousand  (KB)
2^20 ≈ 10^6   = million   (MB)
2^30 ≈ 10^9   = billion   (GB)
2^40 ≈ 10^12  = trillion  (TB)
```

**Time:** there are **86,400 seconds/day** ≈ **~10^5**. So a handy shortcut:
*requests/day ÷ 100,000 ≈ requests/second (QPS)*. 1 million/day ≈ ~12 QPS;
1 billion/day ≈ ~12,000 QPS.

**The estimation recipe:**

1. **Users → QPS.** daily-active-users × actions/user ÷ 86,400 = average QPS.
   Multiply by a **peak factor** (≈2–5×) for the busy hour.
2. **Read/write ratio.** Most systems are read-heavy (often 100:1). Size reads
   and writes separately — they hit different components.
3. **Storage.** writes/day × bytes/write × retention (days/years). Don't forget
   replication (×3 is common) and indexes/overhead.
4. **Bandwidth.** QPS × payload size.

The point isn't the exact figure — it's catching the **infeasible** early. "That's
50 TB/day, so one disk won't do — we must shard" is the kind of conclusion a
30-second estimate gives you, before you've drawn a single box wrong. You'll run
the numbers in code next.
