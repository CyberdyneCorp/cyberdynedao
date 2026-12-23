# Svelte — Basics

Svelte is a framework for building user interfaces with a twist: it is a
**compiler**. Instead of shipping a library that interprets your app in
the browser, Svelte compiles your components into small, fast JavaScript
at build time. The result: less code to write, less code to ship.

The approach here is **small and concrete**: every lesson explains one
idea directly, shows it in a short example you could paste into a
project, and draws the idea as a diagram. After each lesson there is a
short quiz; at the end, a final quiz covers the whole course.

What you will build understanding for, in order:

1. **What Svelte is** and why the compiler approach matters
2. **Single-file components** - markup, logic and style in one file
3. **Reactivity with runes** - `$state` and `$derived`
4. **Props** - passing data into components with `$props`
5. **Events and bindings** - `onclick` and `bind:value`
6. **Logic in markup** - `{#if}` and `{#each}` blocks
7. **Effects** - `$effect` and loading data
8. **Composition** - lifting state up and structuring an app

All examples use **modern Svelte (version 5) with runes**. To follow
along locally, create a project with `npx sv create` (or
`npm create vite@latest` with the Svelte template).
