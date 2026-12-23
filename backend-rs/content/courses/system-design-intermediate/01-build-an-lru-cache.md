# An LRU cache: O(1) get/put with a fixed capacity that evicts the
# least-recently-used key when full. Here a dict holds values and a list
# tracks recency (most-recent at the end). Pure builtins.

capacity = 3
cache = {}        # key -> value
recency = []      # keys, least-recent first

def lru_get(cache, recency, key):
    if key in cache:
        recency.remove(key)
        recency.append(key)          # touch: move to most-recent
        return cache[key]
    return None

def lru_put(cache, recency, capacity, key, value):
    evicted = None
    if key in cache:
        recency.remove(key)
    elif len(cache) >= capacity:
        evicted = recency[0]          # least-recently used
        recency.remove(evicted)
        cache.pop(evicted)
    cache[key] = value
    recency.append(key)
    return evicted                    # the caller reports it (no print inside)

# Drive it through a sequence of operations.
ops = [
    ("put", "a", 1), ("put", "b", 2), ("put", "c", 3),
    ("get", "a", None),                 # 'a' becomes most-recent
    ("put", "d", 4),                    # cache full -> evict LRU (b)
    ("get", "b", None),                 # miss: b was evicted
    ("get", "c", None),
]
for kind, key, value in ops:
    if kind == "put":
        evicted = lru_put(cache, recency, capacity, key, value)
        if evicted is not None:
            print("put", key, "=", value, " (evicted", evicted, ") | order:", recency)
        else:
            print("put", key, "=", value, " | order:", recency)
    else:
        got = lru_get(cache, recency, key)
        print("get", key, "->", got, " | order:", recency)
