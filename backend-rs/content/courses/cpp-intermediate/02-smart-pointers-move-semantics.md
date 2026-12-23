# Smart pointers & move semantics

Smart pointers are RAII for heap memory — they free it automatically.

```cpp
#include <memory>

auto u = std::make_unique<int>(42);   // sole owner; freed at scope end
auto s = std::make_shared<int>(42);   // shared; freed when last owner drops
```

- **`unique_ptr`** — exclusive ownership, zero overhead. Your default.
- **`shared_ptr`** — reference-counted shared ownership. Use only when needed.

## Move semantics

Copying can be expensive. **Moving** transfers ownership of the guts instead of
duplicating them:

```cpp
std::vector<int> a{1, 2, 3};
std::vector<int> b = std::move(a);   // b steals a's buffer; no copy
// a is now empty
```

`std::move` casts to an rvalue so the move constructor runs. `unique_ptr` is
move-only — you transfer it, never copy it.

**Next:** writing generic code with templates.
