# Python concurrency: threads, the GIL & asyncio

Python's concurrency story is dominated by one fact: the **GIL (Global Interpreter
Lock)**. CPython allows only **one thread to execute Python bytecode at a time**,
even on a many-core machine. The consequence is stark and must be internalised:

- **Threads do NOT give CPU parallelism in CPython.** Ten threads doing heavy
  Python computation run no faster than one — they take turns holding the GIL.
- **Threads DO help I/O-bound work**, because the GIL is **released during I/O**
  (and during many numpy/C operations). While one thread waits on the network, the
  others run. So threading is for **waiting**, not **computing**.

Python therefore offers three tools, matched to the workload:

- **`threading`** — concurrency for **I/O-bound** tasks (many network/file waits).
  Shared memory → you still need locks. No CPU speedup.

```python
from concurrent.futures import ThreadPoolExecutor
with ThreadPoolExecutor(max_workers=8) as pool:
    results = list(pool.map(fetch_url, urls))   # great for I/O
```

- **`asyncio`** — **single-threaded** concurrency via an event loop and
  `async`/`await` **coroutines**. Cheaper than threads (no OS thread each, no lock
  worries within one thread), scaling to **tens of thousands** of concurrent I/O
  tasks. The modern choice for high-concurrency I/O (web servers, scrapers).

```python
async def main():
    results = await asyncio.gather(*(fetch(u) for u in urls))
```

- **`multiprocessing`** — **separate processes**, each with its **own Python
  interpreter and GIL**, achieving **true CPU parallelism**. The way to use all
  cores for CPU-bound pure-Python work — at the cost of process overhead and
  having to **pickle** data between processes.

```python
from multiprocessing import Pool
with Pool() as pool:
    results = pool.map(heavy_compute, chunks)   # real multi-core
```

The decision tree every Python developer needs:

```
I/O-bound, lots of waiting?     -> asyncio (or threads)
CPU-bound, pure Python?         -> multiprocessing (escape the GIL)
CPU-bound, numerical?           -> numpy/numba/C-extensions (release the GIL) — next
```

Note: alternative interpreters and recent work (PyPy, and **free-threaded
"no-GIL" CPython**, 3.13+) change this picture, but for now the GIL is the
defining constraint — and choosing the right one of these three is the single most
important Python concurrency decision.
