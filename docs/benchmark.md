# Enigma search measured on Apple M4

Measured on 8 December 2026 using an optimized Rust release build.
The machine reports **Apple M4** and **10 logical CPUs**.
The compiler was `rustc 1.94.1 (e408947bf 2026-03-25)`.
The operating system was macOS 26.5.2, build `25F84`, using the `aarch64-apple-darwin` Rust target.
The build used the release settings in `Cargo.toml`, without extra CPU tuning flags.

Each run checked all 1,054,560 candidates.
Each configuration received one unmeasured warm-up followed by 15 measured runs.
The two configurations ran sequentially.

| Worker threads | Median time (ms) | Minimum time (ms) | Maximum time (ms) |
|---:|---:|---:|---:|
| 1 | 16.447 | 16.358 | 17.722 |
| 10 | 3.756 | 3.695 | 3.896 |

Raw data: [one thread](benchmark-m4-1-thread.csv) and [ten threads](benchmark-m4-10-threads.csv).
Every measured search uniquely recovered the original rotor order and starting positions.

## Conditions

The plaintext was a fictional weather report beginning with `WETTERBERICHT`.
The search received this twelve-letter opening at offset zero.
Ring settings `AAA`, reflector B, and the absence of plugboard swaps were supplied.
The unknown rotor order was `V-II-IV`.
The unknown starting positions were `MCK`.

The timer included worker creation, rotor setup, all candidate checks, result collection, and sorting.
Compilation, encryption, validation, CPU identification, console output, and final plaintext verification were outside the timer.
Most candidates failed on the first letter, so a candidate check usually did not decrypt the entire phrase.

The local wall-clock measurements had no control over other applications or CPU temperature.
The minimum and maximum describe these runs, not a guarantee for future runs.
The measurement does not establish how long a complete wartime Enigma attack would take.

## Suggested post caption

> My Apple M4 searched over a million Enigma rotor configurations in about 3.8 milliseconds using Rust and ten worker threads.
> That is the median of 15 runs, each checking all 1,054,560 candidates.
> The demo used a known twelve-letter opening, with ring settings and plugboard wiring supplied.
> The result shows how fast a constrained search runs today.
> The timing does not measure a complete wartime Enigma break.

Keep the assumptions visible in the recording or caption.
Before publishing, ask a reader unfamiliar with Enigma what they think the timing shows.

## Reproduce the measurements

```sh
cargo build --release
./target/release/enigma-demo bench --threads 1 --runs 15 --csv > one-thread.csv
./target/release/enigma-demo bench --threads 10 --runs 15 --csv > ten-threads.csv
```

Run the commands from the project directory, one after the other.
When you record a new result, use the median and range from your new runs.
