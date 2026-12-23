# GPU and AI-accelerated computing

Modern computational science is increasingly **GPU-accelerated** and
**AI-driven**. A GPU runs thousands of simple cores in parallel, ideal for the
dense linear algebra behind deep learning and molecular simulation. On a cluster
you request one explicitly:

```bash
#SBATCH --gres=gpu:1
module load cuda
nvidia-smi          # check the allocated GPU and its memory
```

The landmark example is **AlphaFold2**: a deep neural network that predicts a
protein's 3D structure from its amino-acid sequence to near-experimental
accuracy — a decades-old grand challenge solved with GPUs and learned
representations. Related tools (ESMFold, RoseTTAFold, the AlphaFold3 family)
extend this to complexes and interactions. Across genomics, AI now powers basecalling
(Oxford Nanopore), variant calling (Google's **DeepVariant**, which reframes
calling as image classification), and expression prediction.

Performance follows a learning/scaling pattern: accuracy rises steeply with
model and data scale, then saturates — diminishing returns set in:

```plot
{"title": "Model accuracy vs training scale", "xLabel": "relative compute / data", "yLabel": "accuracy", "xRange": [0, 10], "yRange": [0, 1.1], "grid": true, "functions": [{"expr": "8*x/(2+x)/9", "label": "saturating gains", "color": "#16a34a"}]}
```

Practical workflow: containerise the model, pin GPU/CUDA versions, request the
GPU through Slurm, and wrap it as a workflow rule so an AI step is just another
reproducible node in the pipeline.

```mermaid
flowchart LR
    SEQ[protein sequence] --> NN[deep network, GPU]
    NN --> STR[predicted 3D structure]
    STR --> DOWN[docking / function analysis]
```

**Next:** check your knowledge.
