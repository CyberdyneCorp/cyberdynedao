# Turn requirements into numbers: QPS, storage, and bandwidth for a
# photo-sharing service. Change the inputs and re-run. Pure arithmetic.

dau = 100_000_000          # daily active users
posts_per_user = 2         # writes per user per day
read_write_ratio = 100     # reads are 100x writes (read-heavy)
avg_post_bytes = 300_000   # 300 KB per photo
peak_factor = 3            # busy-hour multiplier
replication = 3            # copies kept for durability
seconds_per_day = 86_400

writes_per_day = dau * posts_per_user
write_qps = writes_per_day / seconds_per_day
read_qps = write_qps * read_write_ratio

print("writes/day:   ", writes_per_day)
print("avg write QPS:", round(write_qps))
print("peak write QPS:", round(write_qps * peak_factor))
print("avg read QPS: ", round(read_qps))
print("peak read QPS:", round(read_qps * peak_factor))

storage_per_day = writes_per_day * avg_post_bytes * replication
storage_5yr = storage_per_day * 365 * 5

print("storage/day:  ", round(storage_per_day / 1e12, 2), "TB (with 3x replication)")
print("storage/5yr:  ", round(storage_5yr / 1e15, 2), "PB")

read_bandwidth = read_qps * avg_post_bytes
print("read bandwidth:", round(read_bandwidth / 1e9, 1), "GB/s (avg)")
# Conclusion: petabytes of storage + GB/s egress => you MUST shard storage and
# put a CDN in front. The estimate told you that before any code was written.
