## Summary

This video shows how to train your own tiny large language model from scratch on an ordinary PC, with no GPU cluster required. Gary Sims walks through two hands-on projects. The first trains a 10 million parameter model on a roughly 1 megabyte text file containing the complete works of Shakespeare. With a decent GPU this finishes in a few minutes to under an hour, while on a CPU-only mini PC it ran for about 8 hours, so it can be left going overnight. Once trained, you feed the model a prompt such as "to be or not to be" and it generates a completion.

The starting point is a GitHub workshop project called "train an LLM from scratch" by Angelo, which strips Andrej Karpathy's nanoGPT down to the essentials and scales it to a 10 million parameter model you can train in a single session. That project deliberately does not publish the finished code so you write each piece yourself. Gary instead publishes a complete kit: generate.py to prompt the model, train.py to train it, model.py for the plumbing, a downloadable pre-trained checkpoint (checkpointfinal.pt), a readme covering prerequisites like PyTorch, and a data folder with Shakespeare and Sherlock Holmes texts. You install the right PyTorch variant for your hardware (CPU, Nvidia, Intel, or AMD) to get the best acceleration.

To train you run train.py, optionally pointing it at another dataset such as the Sherlock Holmes collection. To generate you run generate.py with a prompt against the checkpoint, and you can pass flags like temperature, top-k, and a seed to influence the output. The Shakespeare model produces text that sounds like Shakespeare but is essentially nonsense, which illustrates both the power and the limits of training on only one megabyte of data.

The second project trains a 24 million parameter model on the TinyStories dataset, a 2.1 gigabyte synthetic collection of very short stories using only vocabulary a three or four year old would understand. Because the sentences are simple and the vocabulary is small, the model learns the relationships between words much faster and produces fluent, consistent short stories, though it cannot answer factual questions like the capital of France. This train.py is more sophisticated: it can auto-size the model, and it can be interrupted and resumed so training can be spread across several days.

Training is driven by arguments such as tokens-per-parameter, which sizes the model automatically (studies suggest 20 is a good optimum), and a maximum step count that you raise to resume, aiming for around 45,000 steps for a good model. Gary notes that going further pulls you down a rabbit hole of ever larger models, including a 50 million parameter model trained on 16,000 public domain books in the cloud, whose results were far less impressive than TinyStories. The takeaway is that building and training these tiny models is a fun, accessible way to understand how large language models actually work.

## Main ideas

- **Tiny LLM on a PC**: You can train a small language model from scratch on a normal PC, with a GPU making it far faster than CPU.
- **10M Shakespeare model**: A 10 million parameter model trains on about 1 megabyte of Shakespeare in minutes on a GPU or roughly 8 hours on CPU.
- **nanoGPT workshop roots**: The project scales Andrej Karpathy's nanoGPT down so you write the whole GPT training pipeline yourself.
- **The training kit**: The kit includes train.py to train, generate.py to prompt, model.py plumbing, a downloadable checkpoint, and datasets.
- **PyTorch variants**: You must install the PyTorch build matching your hardware, whether CPU, Nvidia, Intel, or AMD, for best acceleration.
- **Generation flags**: Generation is controlled with a prompt plus flags like temperature, top-k, and seed that shape the output.
- **TinyStories dataset**: TinyStories is a 2.1 gigabyte synthetic set of simple short stories that lets a small model learn fluently and fast.
- **Interruptible training**: The bigger 24 million parameter model can be stopped and resumed with a higher max-steps, spreading training over days.
- **Tokens per parameter**: The tokens-per-parameter argument auto-sizes the model, with about 20 cited as a good optimum, targeting near 45,000 steps.

## Mindmap

```mermaid
mindmap
  root((Train A Tiny LLM))
    Shakespeare Model
      10 million parameters
      1 megabyte data
      Minutes on GPU
      8 hours on CPU
    The Kit
      train script
      generate script
      model plumbing
      Downloadable checkpoint
    TinyStories Model
      24 million parameters
      Gigabyte scale data
      Simple vocabulary
      Fluent short stories
    Training Controls
      Tokens per parameter
      Max steps 45000
      Interrupt and resume
      Temperature and top-k
    Learning Goal
      Understand how LLMs work
      Scale up later
```
