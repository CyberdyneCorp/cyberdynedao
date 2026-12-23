# Simulate a tiny accumulator CPU: fetch-decode-execute a small program,
# then plot register activity and cycles-per-instruction over the run.
import numpy as np
import matplotlib.pyplot as plt

# A 4-register machine. Instruction = (opcode, dst, src_or_imm, src2).
# Opcodes: 0 LOADI (dst=imm), 1 ADD (dst=src1+src2), 2 SUB, 3 OUT (print reg).
NOP, LOADI, ADD, SUB, OUT = -1, 0, 1, 2, 3

# Program: compute (10 + 5) then (result - 3) into registers, output each step.
program = [
    (LOADI, 0, 10, 0),   # r0 = 10
    (LOADI, 1, 5, 0),    # r1 = 5
    (ADD, 2, 0, 1),      # r2 = r0 + r1 = 15
    (LOADI, 3, 3, 0),    # r3 = 3
    (SUB, 2, 2, 3),      # r2 = r2 - r3 = 12
    (OUT, 2, 0, 0),      # output r2
]

# Per-opcode cycle cost (models a multi-cycle machine, not single-cycle).
cost = {LOADI: 1, ADD: 2, SUB: 2, OUT: 3}

regs = np.zeros(4, dtype=int)
pc = 0
cycle = 0
reg_trace = []      # snapshot of all registers after each instruction
cpi_trace = []      # cycles taken by each instruction
outputs = []

# Fetch-decode-execute loop, all at module level.
while pc < len(program):
    op, dst, a, b = program[pc]     # FETCH + DECODE
    if op == LOADI:                 # EXECUTE
        regs[dst] = a
    elif op == ADD:
        regs[dst] = regs[a] + regs[b]
    elif op == SUB:
        regs[dst] = regs[a] - regs[b]
    elif op == OUT:
        outputs.append(int(regs[dst]))
    cycle += cost[op]
    cpi_trace.append(cost[op])
    reg_trace.append(regs.copy())
    pc += 1                         # next instruction

reg_trace = np.array(reg_trace)
steps = np.arange(1, len(program) + 1)
avg_cpi = cycle / len(program)

print("program output:", outputs)         # [12]
print(f"total cycles = {cycle}, instructions = {len(program)}")
print(f"average CPI = {avg_cpi:.2f}")

fig, (ax1, ax2) = plt.subplots(1, 2, figsize=(11, 4))
colors = ["#2563eb", "#16a34a", "#dc2626", "#9333ea"]
for r in range(4):
    ax1.plot(steps, reg_trace[:, r], marker="o", color=colors[r], label=f"r{r}")
ax1.set_xlabel("instruction #"); ax1.set_ylabel("register value")
ax1.set_title("Register activity over the run"); ax1.legend(); ax1.grid(True)

ax2.bar(steps, cpi_trace, color="#0ea5e9")
ax2.axhline(avg_cpi, ls="--", color="#dc2626", label=f"avg CPI = {avg_cpi:.2f}")
ax2.set_xlabel("instruction #"); ax2.set_ylabel("cycles")
ax2.set_title("Cycles per instruction"); ax2.legend(); ax2.grid(True, axis="y")
plt.tight_layout(); plt.show()

# Try it yourself:
#   1. Add more ADD/SUB instructions and watch the average CPI climb.
#   2. Change the cost dict to model a single-cycle machine (all costs = 1).
