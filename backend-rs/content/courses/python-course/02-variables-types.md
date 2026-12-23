# Variables & Types

Python is **dynamically typed** — assign a value and the variable exists, no
declaration needed.

```python
name = "Ada"        # str
age = 36            # int
pi = 3.14159        # float
ready = True        # bool
```

Inspect a type with `type(x)`; format text with f-strings:

```python
print(f"{name} is {age}")        # Ada is 36
print(f"pi to 2dp = {pi:.2f}")   # pi to 2dp = 3.14
```

## The everyday collections

```python
nums = [1, 2, 3]            # list — ordered, mutable
nums.append(4)             # [1, 2, 3, 4]
nums[0], nums[-1]          # 1, 4   (0-based; -1 is the last)

user = {"name": "Ada", "role": "admin"}   # dict — key -> value
user["role"]               # "admin"
user.get("email", "—")    # default if the key is missing
```

Rule of thumb: a **list** for an ordered collection, a **dict** when you look
things up by name.

**Next:** how Python actually runs the file you wrote.
