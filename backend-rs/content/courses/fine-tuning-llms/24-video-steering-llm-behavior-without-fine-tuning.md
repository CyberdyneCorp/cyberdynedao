## Summary

This video presents a third way to change how a large language model behaves, sitting alongside prompt engineering and fine-tuning. Prompt engineering sets behavior through the system prompt, while fine-tuning changes the weights but requires enough demonstration data and enough compute. The alternative shown here is called steering: you intervene on the model's internal activations at inference time, without rewiring anything and without changing any weights. The presenter compares this to neurostimulation, where neuroscientists stimulate specific neurons or brain regions with electrodes to trigger or inhibit actions, without modifying the brain itself. As a demonstration, a Llama 3.1 8B model is steered to become obsessed with the Eiffel Tower, to the point it claims to be a large metal structure rather than a large language model.

To understand steering, the video recaps how an LLM works internally. Autoregressive transformer models generate one token at a time through a stack of layers, each with an attention block and a feed forward block. Between layers, a hidden state vector is passed along; this vector lives in a high dimensional activation space of a few thousand dimensions and represents the model's internal state. The key concept is the linear representation phenomenon: LLMs tend to represent interpretable concepts as vectors in the activation space, and because vectors can be added, you can combine or reinforce concepts. The classic Word2Vec King minus Man plus Woman example illustrates this arithmetic, and the video notes that for a concept the direction of the vector matters more than its length.

The video adds important nuances. Concepts are encoded as distributed patterns across neurons, a property called superposition, which lets models represent more concepts than they have dimensions. Different layers play different roles: early layers activate when a concept has just appeared in the input, late layers activate when the model is about to output that token, and middle layers are where abstract reasoning happens. Middle layers are therefore the most useful place to steer when you want to influence the model without forcing exact wording.

Steering itself is simple in practice. Given a normalized concept vector V and the activation X at the output of a chosen layer, you add V scaled by a coefficient to X. In Hugging Face Transformers this is done with a hook, a function attached to the model that fires during the forward pass and adds the scaled vector at, for example, layer 15 of the 32-layer Llama model. The coefficient controls the strength: at 4.0 the model drifts toward food and bakeries, at 8.0 it talks about wine and travel and starts pretending to be the Eiffel Tower. Push the coefficient too high and the model derails into gibberish, so choosing a good coefficient matters.

Finally, the video explains where steering vectors come from. Contrastive activation gathers positive and negative example prompts and subtracts the average negative activation from the average positive activation; this has sometimes outperformed prompt engineering and supervised fine-tuning. Sparse autoencoders are an unsupervised alternative that produce a large library of interpretable concept vectors, though the vectors usually lack labels, which is where the Neuronpedia website helps you browse and find features. Steering needs no fine-tuning, lets you control intensity and hold it across the whole generation, but it can be hard to find a stable sweet spot and it only works for concepts the model already represents; it will not teach the model new knowledge.

## Main ideas

- **Steering**: a third way to change LLM behavior that intervenes on activations at inference time without altering weights.
- **Neurostimulation analogy**: like stimulating brain neurons with electrodes, steering nudges chosen neurons without modifying the model.
- **Activation space**: between layers the model passes a high dimensional hidden state vector representing its internal thoughts.
- **Linear representation**: LLMs tend to encode concepts as vectors you can add, so summing a car vector and a red vector gives a red car.
- **Direction over length**: a concept vector's direction sets which concept it is, while its length sets only how strongly it is expressed.
- **Superposition**: concepts are distributed across neurons, letting the model hold more concepts than it has dimensions.
- **Middle layers**: early layers echo input tokens and late layers predict output, but middle layers hold abstract reasoning and are best to steer.
- **Hooks and coefficient**: a forward-pass hook adds the scaled vector, and the coefficient controls strength before the model derails into gibberish.
- **Finding vectors**: contrastive activation and sparse autoencoders produce steering vectors, with Neuronpedia helping you locate labeled features.

## Mindmap

```mermaid
mindmap
  root((Steering LLMs))
    Motivation
      No fine-tuning
      Inference time only
      Neurostimulation analogy
    Internals
      Transformer layers
      Hidden state vector
      Activation space
    Linear representation
      Concepts as vectors
      Add vectors
      Direction over length
      Superposition
    Layers matter
      Early echo input
      Late predict output
      Middle abstract reasoning
    How to steer
      Add scaled vector
      Forward pass hook
      Steering coefficient
    Finding vectors
      Contrastive activation
      Sparse autoencoders
      Neuronpedia
    Limits
      Hard sweet spot
      No new knowledge
```