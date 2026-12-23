# Oxeylyzer repl

## Building with cargo

To use the analyzer, clone the repo and make sure you have rust nightly installed. If you have, skip the next step.

To install rust, visit [the official installation page](https://www.rust-lang.org/learn/get-started) and follow the instructions there. When installing, make sure you add rust to PATH. Once you have
installed, you may need to restart in order for the command to be recognised. After restarting, you can try running `rustup install nightly` and `rustup default nightly` to make sure the compiler
can use all unstable features.

Once you have done this, you can open a terminal in the folder you cloned into, and run `cargo run --release`. This will build and run the project. For future uses you can use this command again,
or `cargo install --path ./` from within the root folder of the project, which makes it runnable from anywhere as `kbmodel`!

## Using the repl

Run it from the project folder: the repl reads its layouts and language data from `static/` relative to the working directory.

The commands:

- `rank` — rank all layouts for the loaded language, highest first (`-a` reverses the order)
- `analyze <layout>` — analyze one layout
- `compare <layout> <layout>` — compare two layouts
- `sfbs <layout>` — the top same-finger bigrams in a layout (`-c` how many)
- `sfts <layout>` — the top same-finger trigrams in a layout (`-c` how many)
- `ngram <ngram>` — information about a certain n-gram; for bigrams, skipgram info is provided
- `quit` — quit

## Data

Layouts live in `static/layouts/<language>/` — three rows of ten keys each — and the corpus frequencies they are measured
against in `static/language_data/<language>.json`.

## Licence

Apache-2.0 — see [LICENCE.md](LICENCE.md). Data provenance, the independent-implementation statement and the non-affiliation notice: [NOTICE](NOTICE). The licence-posture decision and its clean-room process: [ADR 0002](docs/adr/0002-apache-posture-no-monkeytype-material.md).
