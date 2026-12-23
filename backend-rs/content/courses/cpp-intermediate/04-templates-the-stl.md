# Templates & the STL

**Templates** let you write code once that works for any type — the compiler
stamps out a version per type used.

```cpp
template <typename T>
T max_of(T a, T b) {
    return (a > b) ? a : b;
}
max_of(3, 7);       // int
max_of(2.5, 1.0);   // double
```

## The Standard Template Library

Battle-tested generic containers and algorithms:

```cpp
#include <vector>
#include <map>
#include <algorithm>

std::vector<int> v{5, 2, 8, 1};
std::sort(v.begin(), v.end());                 // 1 2 5 8
auto it = std::find(v.begin(), v.end(), 8);

std::map<std::string, int> ages{{"Ada", 36}};
ages["Bob"] = 40;
```

Containers (`vector`, `map`, `set`, `unordered_map`) + algorithms (`sort`,
`find`, `transform`, `accumulate`) cover most day-to-day needs — reach for them
before hand-rolling.

**Next:** test what you've learned.
