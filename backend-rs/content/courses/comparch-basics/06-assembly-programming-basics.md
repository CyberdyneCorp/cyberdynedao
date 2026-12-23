# Assembly programming basics

**Assembly** is a human-readable, one-to-one view of machine instructions. We use
**RISC-V** (a clean, free, modern RISC ISA used from microcontrollers to
supercomputers), but **MIPS** and **ARM** look almost identical.

## A first program

RISC-V has 32 integer registers (`x0`-`x31`, `x0` is always zero) and a
load/store design: only `lw`/`sw` touch memory; everything else works on
registers.

```c
/* The C we want to translate */
int add3(int a, int b, int c) {
    return a + b + c;
}
```

```python
# A Python model of the same register machine
def add3(a, b, c):
    t0 = a + b       # add t0, a0, a1
    t0 = t0 + c      # add t0, t0, a2
    return t0        # mv a0, t0 ; ret

print(add3(2, 3, 4))   # 9
```

In RISC-V assembly that is literally:

```c
/* RISC-V assembly (a0,a1,a2 = args; a0 = return value) */
add3:
    add  t0, a0, a1     /* t0 = a + b           */
    add  a0, t0, a2     /* a0 = t0 + c (return) */
    ret
```

## The stack and the calling convention

The **stack** is a region of memory that grows downward, addressed by the **stack
pointer** (`sp`). Functions use it for local variables and to save registers. The
**calling convention** is the ABI agreement so any function can call any other:

- Arguments go in `a0`-`a7`; the return value comes back in `a0`.
- **Caller-saved** registers (`t0`-`t6`) may be clobbered by a call; save them if
  you need them after.
- **Callee-saved** registers (`s0`-`s11`) must be preserved by the function that
  uses them.
- The **return address** is in `ra`; nested calls save it on the stack.

```mermaid
flowchart TB
  HI["high addresses"] --> ARGS["caller frame"]
  ARGS --> RA["saved ra + saved s-regs"]
  RA --> LOCALS["locals"]
  LOCALS --> SP["sp (grows down)"]
```

A function with locals or calls builds a **stack frame** in its prologue and tears
it down in its epilogue:

```c
/* prologue: make room and save ra; epilogue: restore and return */
myfunc:
    addi sp, sp, -16    /* allocate frame      */
    sw   ra, 12(sp)     /* save return address */
    /* ... body, may call other functions ... */
    lw   ra, 12(sp)     /* restore             */
    addi sp, sp, 16     /* free frame          */
    ret
```

> **Practical insight:** stack depth grows with each nested call. Unbounded
> recursion overflows the stack -- the cause of the classic "stack overflow"
> crash. Compilers exploit the convention to inline and to keep hot variables in
> registers.

**Next:** how the CPU talks to the outside world -- I/O and buses.
