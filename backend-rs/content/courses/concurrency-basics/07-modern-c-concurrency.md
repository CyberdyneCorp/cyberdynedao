# Modern C++ concurrency

Unlike Python, C++ has **no GIL** — threads run with **true parallelism** across
cores, which is why C++ (with CUDA) is the language of high-performance computing.
Since C++11 the standard library has first-class concurrency.

**`std::thread`** — launch a thread directly:

```cpp
#include <thread>
void work(int id) { /* ... */ }
std::thread t1(work, 1);
std::thread t2(work, 2);
t1.join();                 // wait for completion
t2.join();
```

**`std::async` / `std::future`** — task-based: run a function asynchronously and
get its result later via a **future** (often nicer than raw threads):

```cpp
#include <future>
std::future<int> fut = std::async(std::launch::async, compute, x);
int result = fut.get();    // blocks until ready
```

**Synchronization** mirrors the primitives you met, with **RAII** making them
safe:

```cpp
std::mutex m;
{
    std::lock_guard<std::mutex> lk(m);   // auto-unlocks at end of scope
    shared += 1;
}
std::atomic<int> counter{0};
counter.fetch_add(1);                    // lock-free atomic increment
```

Because C++ threads are real and the compiler/CPU **reorder** memory operations,
C++ exposes a **memory model** (`std::memory_order`) so you can reason about what
one thread sees of another's writes (Intermediate course) — power that also means
a **data race in C++ is undefined behaviour**: it can crash, corrupt, or silently
misbehave. No GIL to save you.

The modern toolkit also includes higher-level options: **`std::jthread`** (C++20,
auto-joining + cooperative cancellation), **parallel STL algorithms**
(`std::execution::par` — `std::sort(std::execution::par, ...)` parallelises across
cores for free), **OpenMP** pragmas for easy loop parallelism, and **Thread
Building Blocks (TBB)** for task graphs.

The C++ mindset: you have **real parallelism and total control** — and therefore
**total responsibility**. You manage lifetimes (`join`), avoid data races
(undefined behaviour), and respect the memory model. That control is exactly why,
when raw compute speed matters, the path runs through modern C++ — and onto the
GPU with CUDA (Advanced course).
