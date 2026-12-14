# Enigma on an M4

Enigma was a cipher machine that the German armed forces used to encrypt messages before and during the Second World War.
It looked like a typewriter. Each key press sent an electric current through a plugboard, a set of rotating wheels called rotors, and a reflector, then back again to light the encrypted letter on a lamp board.
The rotors turned after every key press, so the same letter encrypted differently each time.
Polish codebreakers first broke Enigma in the 1930s.
British codebreakers at Bletchley Park built on their work. They used electromechanical machines called Bombes to search for the daily settings, often by guessing a phrase that was likely to appear in a message.

This project is a Rust terminal app that encrypts a message with an Enigma I simulator, searches its rotor settings, and recovers the message.
The app uses only the Rust standard library.

The search uses a **crib**, a known phrase in the plaintext.
The search checks all **1,054,560 rotor orders and starting positions** with supplied ring settings, reflector, plugboard connections, and crib location.
These assumptions make the demo fast. The result does not measure a complete wartime Enigma attack.

## Run the demo

Use Rust 1.88 or later with Cargo, then run:

```sh
cd ~/Projects/enigma-demo
cargo run --release -- demo
```

The demo encrypts a fictional German weather report, searches the settings, and checks the recovered message against the original.
The default phrase is `WETTERBERICHT`, meaning “weather report”.
The search receives the ciphertext and phrase. The original rotor order and starting positions are withheld from the search.

For a screen recording, build once so compiler output stays out of the recording:

```sh
cargo build --release
clear
./target/release/enigma-demo demo
```

The terminal shows the supplied assumptions, elapsed time, candidate count, recovered settings, and plaintext.
There are no artificial delays in the demo.

## Encrypt or decrypt a message

```sh
cargo run --release -- encrypt --text 'HELLO WORLD'
# ILBDAAMTAZ

cargo run --release -- encrypt --text ILBDAAMTAZ
# HELLOWORLD
```

Each command resets the machine to the specified starting positions.
Use the same settings and starting positions for encryption and decryption.
The app converts lowercase letters to uppercase and removes whitespace.
Numbers, punctuation, and non-ASCII letters produce an error so input changes are explicit.

The simulator supports three distinct rotors from I through V.
You can adjust the rings, choose either reflector B or C, and connect up to ten plugboard pairs.
The plugboard swaps pairs of letters before and after the signal passes through the rotors.
The implementation includes the middle rotor's double step: it can move on consecutive presses.

```sh
cargo run --release -- encrypt \
  --text 'ATTACK AT DAWN' \
  --rotors II-IV-V --positions WXC --rings BUL \
  --reflector B --plugboard 'AV BS CG DL FU HZ IN KM OW RX'
```

Rotor order, positions, and ring settings are written **left to right**, as seen by the operator.
Positions mean the window letters before the first press.
Ring letters A through Z correspond to historical settings 01 through 26.

## Crack a supplied ciphertext

The default demo produces this ciphertext:

```sh
cargo run --release -- crack \
  --text BZPBSDDTLHYYQWYTZUVXJLYYQFGTIZVCEPXAVJUOEZOGJEXZJSICBVHDEG \
  --crib WETTERBERICHT --threads 10
```

The search recovers rotor order `V-II-IV` and starting positions `MCK`.
Defaults are rings `AAA`, reflector B, and no plugboard swaps.
If a message uses other settings, supply them with `--rings`, `--reflector`, and `--plugboard`.

Use `--offset` when the phrase begins later in the message.
The offset counts letters from zero after whitespace is removed.
For example, this demo places the phrase after six letters:

```sh
cargo run --release -- demo \
  --text 'ANFANG WETTERBERICHT FUER MORGEN SONNIG' \
  --crib WETTERBERICHT --offset 6 --rings BUL \
  --plugboard 'AV BS CG DL FU HZ IN KM OW RX'
```

A short phrase can match several settings.
The app reports the total matches and displays up to ten.
Multiple matches remain unresolved until you supply more information.
Use a longer phrase to narrow the result.
No matches produces a nonzero exit status.

## Measure your machine

```sh
cargo run --release -- bench --threads 1 --runs 15
cargo run --release -- bench --threads 10 --runs 15
cargo run --release -- bench --threads 10 --runs 15 --csv > results.csv
```

Without `--threads`, the app uses the available logical CPU count, capped at 60 workers.
Each benchmark performs one unmeasured warm-up followed by the requested number of searches.
Every search checks the full candidate space and verifies that it recovered the original settings uniquely.
The benchmark uses the fixed default message, phrase, and machine settings for comparison between runs.

The timer includes rotor setup, worker creation, candidate checks, result collection, and sorting.
The timer excludes compilation, message encryption, input validation, CPU identification, console output, and final plaintext verification.
Candidates are rejected as soon as one crib letter disagrees.
The rate therefore counts candidate checks, not full message decryptions.
Later crib offsets require additional rotor stepping for every candidate.

See [measured M4 results](docs/benchmark.md) for timings, raw data, and a suggested caption.
Rerun the benchmark before recording: background activity, temperature, and power settings can change the result.

## Search limits

The simulator models the three-rotor Enigma I.
The Apple M4 is the computer running the simulator.
The naval four-rotor Enigma M4 is a different machine.

The search varies these settings:

- Which three of five rotors are installed, including their order: 60 possibilities.
- Their starting window letters: 17,576 possibilities per order.

The search assumes these inputs are known:

- All three ring settings.
- The reflector and plugboard connections.
- A correct plaintext phrase and its location.

Unknown plugboard connections require a different, much larger attack.
This app does not reconstruct a historical Bombe or implement a ciphertext-only attack.
The timing cannot be extrapolated into a claim about breaking arbitrary wartime traffic.
Read [the mechanics, sources, and independent examples](docs/research.md) for details.

## Check or extend the code

```sh
cargo test --release
cargo clippy --all-targets -- -D warnings
cargo fmt --check
```

- `src/enigma.rs` implements the machine and input validation.
- `src/crack.rs` searches the settings with scoped Rust threads.
- `src/main.rs` provides `demo`, `encrypt`, `crack`, and `bench` commands.
- `tests/` checks independent ciphertext examples, stepping, reciprocity, search recovery, and command behavior.

Run `cargo run --release -- --help` for all options.
