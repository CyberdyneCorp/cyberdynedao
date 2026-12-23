# Why deep learning works

Classical ML leans on hand-crafted features. **Deep learning** learns the
features too: each layer transforms the previous one into a more useful
representation — edges → textures → parts → objects, for vision. Three things
made it explode in the 2010s:

- **Data** — internet-scale labelled datasets.
- **Compute** — GPUs/TPUs do the dense matrix multiplies at the core of
  training in parallel, thousands of times faster than CPUs.
- **Algorithms** — ReLU, better initialisation, batch/layer norm, Adam, and
  architectures (CNNs, Transformers) that match the structure of the data.

Everything runs on **tensors** — n-dimensional arrays (a batch of images is a
4-D tensor: batch × height × width × channels). Frameworks like PyTorch and
TensorFlow give you tensors **on the GPU** plus **automatic differentiation**,
so you describe the forward computation and get backprop for free. The rest of
this course is about using them well.
