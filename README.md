# ladybug-gen

Procedural beetles in Rust. 22 species, mostly ladybugs and a few leaf beetles.

![reel](media/reel.gif)

Each shell is a mirrored outline turned into a dome, with small pits and a seam on top. Spots and stripes are signed distance shapes with noise on the edges. Every frame of the reel has its own seed, so the same species never comes out identical.

Highlights are painted by hand for each species and broken up by the pits. Colors are matched to a reference video with the Python scripts in `tools`.

![species](media/species.png)

The beetles are in `src/species`, shells and legs in `src/anatomy.rs`.

Same idea with other insects: [dragonfly-gen](https://github.com/tantaneity/dragonfly-gen), [moth-gen](https://github.com/tantaneity/moth-gen)
