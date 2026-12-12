# Computer Arithmetic: Algorithms and Hardware Designs

Original study notes for Behrooz Parhami’s second edition (Oxford University Press, 2010; ISBN 9780195328486). The guide follows all 28 chapters and Appendix A, with 174 numbered sections. Each chapter is written to be studied on its own, with derivations, worked examples and solved practice problems; the textbook remains a useful reference for its figures and assigned exercises.

- [Start reading in Markdown](chapters/00.md)
- [Open the chapter index](chapters.json)
- [Author’s edition, complete contents, errata and slides](https://web.ece.ucsb.edu/~parhami/text_comp_arit.htm)

## Read locally

Serve this directory rather than opening the HTML as a file, so the browser can fetch the chapter index and Markdown:

```sh
python3 -m http.server 8000 --bind 127.0.0.1
```

Open http://127.0.0.1:8000. The reader has a chapter index, section links, full-text search and highlighted source previews. An internet connection is necessary to fetch the pinned reader libraries from their CDNs. The Markdown and examples can also be read directly from the repository without those libraries.

## Run the examples

No Python or Rust package dependencies. Use Python 3.9+ and a Rust compiler supporting the 2021 edition.

```sh
python3 examples/prefix_adder.py
python3 examples/isqrt.py

rustc --edition=2021 examples/prefix_adder.rs -o /tmp/prefix-adder-study
/tmp/prefix-adder-study
rustc --edition=2021 examples/isqrt.rs -o /tmp/isqrt-study
/tmp/isqrt-study
```

The adder checks every pair of bytes with both carry-in choices. The square root checks all 16-bit inputs and 23 boundary inputs for the 64-bit contract. These programs model the algorithms; they do not measure RTL timing or synthesis cost.

The MIT license covers the original material in this repository, not the linked textbook or author resources.
