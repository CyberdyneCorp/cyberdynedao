# The MapReduce pattern — map to key/value pairs, shuffle (group by key),
# reduce — is the foundation of big-data processing. Implement it on a small
# dataset with pure builtins (the same logic Spark runs across a cluster).

documents = [
    "data pipelines move data",
    "pipelines transform data reliably",
    "reliable data builds trust",
]

# MAP: each document -> list of (word, 1), done independently (parallelisable).
mapped = []
for doc in documents:
    for word in doc.split():
        mapped.append((word, 1))
print("map emitted", len(mapped), "pairs")

# SHUFFLE: group values by key.
grouped = {}
for word, count in mapped:
    if word in grouped:
        grouped[word] = grouped[word] + [count]
    else:
        grouped[word] = [count]

# REDUCE: combine each key's values (sum).
reduced = {}
for word in grouped:
    total = 0
    for c in grouped[word]:
        total = total + c
    reduced[word] = total

print("word counts (sorted by count desc):")
items = []
for word in reduced:
    items.append((reduced[word], word))
items.sort(key=lambda pair: (-pair[0], pair[1]))
for count, word in items:
    print("  ", word, "->", count)
# Map and reduce are independent per record/key -> the framework runs them in
# parallel across machines and re-runs only failed chunks.
