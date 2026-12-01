# Advent of Code 2026

My [Advent of Code 2026](https://adventofcode.com/2026) solutions in Rust. Each day is its own binary in `src/bin/` (`01.rs`, `02.rs`, …), with the puzzle's example as a test.

## Setup (once)

Save your adventofcode.com `session` cookie as `AOC_SESSION` in `~/.env.private` (or export it). In the browser: DevTools → Application → Cookies → adventofcode.com → `session`.

```bash
read -rs V && printf 'AOC_SESSION=%s\n' "$V" >> ~/.env.private; unset V
```

## Daily use

```bash
make new DAY=02    # new src/bin/02.rs from the template + download input
make test DAY=02   # run the example tests
make run DAY=02    # run on your input
```

Inputs land in `inputs/` and aren't committed. Advent of Code asks that inputs not be shared.

| Day | Puzzle | Stars |
|---|---|---|
| 01 | [Dusty Shed](https://adventofcode.com/2026/day/1) | ⭐⭐ |
