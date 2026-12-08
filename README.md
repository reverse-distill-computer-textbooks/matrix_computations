# Matrix Computations: study companion

Original notes for Gene H. Golub and Charles F. Van Loan, *Matrix Computations*, fourth edition (Johns Hopkins University Press, 2013; ISBN 9781421407944). The guide follows the [publisher’s chapter and section order](https://www.press.jhu.edu/books/title/10678/matrix-computations). The explanations, checks and examples are original. This is not a substitute for the book’s proofs, exercises or extensive references.

## Read locally

From the repository root:

```sh
python3 -m http.server 8000 --bind 127.0.0.1
```

Open `http://localhost:8000/`. The reader supports mobile navigation, section bookmarks, full-text search, and highlighted code previews. It loads pinned Markdown, sanitizer and highlighting assets from a CDN; all Markdown is also available directly under [chapters](chapters/).

## Run the examples

Use Python 3.10+ and Rust 2021. No third-party packages are needed for the examples.

```sh
python3 examples/blocked.py
rustc --edition=2021 -D warnings examples/blocked.rs -o blocked-lab
./blocked-lab

python3 examples/pivot.py
rustc --edition=2021 -D warnings examples/pivot.rs -o pivot-lab
./pivot-lab
```

The [blocked multiplication lab](chapters/blocks-lab.md) checks exact products over asymmetric shapes and edge tiles. The [pivoted LU lab](chapters/pivot-lab.md) checks the row permutation, reconstruction, solution and residual separately. Neither lab is a performance claim or a production implementation.

The [MIT license](LICENSE) covers this companion’s original material, not the referenced book or the reader’s third-party libraries.
