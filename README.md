# Rainbow Diamond

A rotating, faceted diamond that is rendered live in the
terminal as ANSI-colored ASCII graphics, complete with a rainbow color gradient
that travels through the color spectrum over time.

## Inspiration

The core idea (rotation, perspective projection, Z-buffer, ASCII brightness scale via
the dot product of normal and light direction) is based on the famous `donut.c` by Andy Sloane made in 2006.

## How tun run it

```
cargo run
```

or

```
cargo run --release
```

to compile it.

**To exit:** Ctrl+C.

