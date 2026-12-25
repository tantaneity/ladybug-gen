# ladybug-gen

Twenty-two beetles, zero photos. Every one is drawn from numbers: a profile curve for the shell, a handful of signed distance marks for the pattern, and a light.

A ten second reel flashes a new beetle every tenth of a second, a hundred in total. Species repeat, individuals don't. Each slot gets its own seed, so spots shift a little, edges fray differently, and the left wing never quite matches the right one.

## How a beetle is built

The shell starts as half an outline, mirrored over the suture and inflated into a dome. Pits, waves and the seam between the wings go on top as relief. Pigment comes next, in layers of spots, blobs and strokes with ragged edges and optional halos.

Highlights are the odd part. Instead of tracing a softbox, each species lists the shape of its reflections, and the pitted surface breaks them into sparkles. Smooth shells keep a clean glassy patch. Rough ones glitter.

Legs and antennae are tapered segments with bristles and tiny claws.

## Layout

```
src/shape.rs      outlines and the dome under them
src/pattern.rs    spots, blobs, strokes, layers, halos
src/anatomy.rs    shells, limbs, relief, pigment
src/render.rs     light, occlusion, highlights
src/species/      one function per beetle
```

Rust, CPU only. `glam` for vectors, `rayon` for cores, `png` for output.
