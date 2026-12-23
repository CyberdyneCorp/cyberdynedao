# Nodal analysis: solve a resistor network the way SPICE does.
# Build the conductance matrix G, solve G v = i for node voltages.
import numpy as np
import matplotlib.pyplot as plt

# Circuit: 10 V source through R1 to node 1; R2 from node1->node2;
#          R3 from node2->ground; R4 from node1->ground.
Vs = 10.0
R1, R2, R3, R4 = 100.0, 220.0, 330.0, 470.0

# KCL at nodes 1 and 2 (ground = 0). The source+R1 becomes a Norton current.
G = np.array([
    [1/R1 + 1/R2 + 1/R4, -1/R2],
    [-1/R2,               1/R2 + 1/R3],
])
i = np.array([Vs/R1, 0.0])

v = np.linalg.solve(G, i)          # node voltages [V1, V2]
i_R2 = (v[0] - v[1]) / R2          # current through R2
i_R3 = v[1] / R3                   # current through R3

print(f"node 1 = {v[0]:.3f} V,  node 2 = {v[1]:.3f} V")
print(f"I(R2) = {i_R2*1000:.2f} mA,  I(R3) = {i_R3*1000:.2f} mA")
print(f"KCL check at node 2: in {i_R2*1000:.2f} mA == out {i_R3*1000:.2f} mA")

plt.figure(figsize=(6, 3.5))
plt.bar(["node 1", "node 2"], v, color=["#2563eb", "#16a34a"])
plt.ylabel("voltage (V)"); plt.title("Solved node voltages")
plt.grid(True, axis="y"); plt.show()

# Try it yourself:
#   1. Change R4 to 1e9 (open it) and re-solve - node 1 rises.
#   2. The MATLAB equivalent uses the backslash solve operator: v = G \ i;
