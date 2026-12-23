# Memory & RAII

C++ gives you manual control of memory — and the discipline to manage it.

- **Stack**: automatic, fast, freed when scope ends. Default choice.
- **Heap**: manual (`new`/`delete`), lives until you free it. Easy to leak.

```cpp
int a = 5;             // stack — gone at end of scope
int* p = new int(5);   // heap — YOU must `delete p;`
```

## RAII — the core C++ idea

**Resource Acquisition Is Initialization**: tie a resource's lifetime to an
object's scope, so the destructor frees it automatically — no manual `delete`,
no leaks even when exceptions fire.

```cpp
{
    std::vector<int> data(1000);   // acquires memory
}   // <- destructor runs here, memory freed automatically
```

Files, locks, sockets, memory — all managed by RAII wrappers. The takeaway:
**don't write raw `new`/`delete`**; let objects own their resources.

**Next:** the smart pointers that make RAII effortless.
