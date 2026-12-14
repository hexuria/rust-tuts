# The PDF books

The course is published as free PDFs, generated from this repository:

| PDF | What it holds | Pages (commit of the first build) |
|---|---|---|
| `rust-tuts.pdf` | the complete book: preface, all three parts, license page | about 1,450 |
| `parts/01-basics.pdf`, `parts/02-advanced.pdf`, `parts/03-patterns.pdf` | one part: its overview and its lessons | about 330, 490, 640 |
| `lessons/<package>.pdf` (37 files) | one lesson, bite-size | 23 to 59 each |

Every lesson chapter has the same shape:

1. **Primer** (`primer.md`): the big picture, mental models, why Rust works this way, what the exercises assume, a glossary and common misconceptions.
2. **The lesson** (`README.md`): rules, worked examples, quizzes, graded exercises, cheat sheet. The line under each code block names the file that backs it.
3. **Answers and solutions**: the quiz answers and solutions the README folds away, collected at the end with links both ways. Hints stay in place.
4. **The exercise code**: `src/exercises.rs` and `src/solutions.rs`, read from the crate when the PDF is built.

## Getting the PDFs

- **From a release:** the [Releases page](https://github.com/hexuria/rust-tuts/releases) has the PDFs of each tagged edition, no sign-in needed. See [Publishing a release](#publishing-a-release).
- **From CI:** every push to `main` runs the `Build the PDF books` job in [ci.yml](../.github/workflows/ci.yml). Open the latest successful run under the repository's Actions tab and download the `rust-tuts-pdfs` artifact (kept for 90 days).
- **Locally:** install Typst (below), then from the repo root:

  ```sh
  cargo xtask book                                  # all 41 PDFs into target/book/pdf/
  cargo xtask book course/01-basics/05-ownership    # just one lesson's PDF
  cargo xtask book --no-pdf                         # only the Typst sources, in target/book/typ/
  cargo xtask book --verbose                        # also list README blocks that differ from their files
  ```

  A full build takes under a minute.

## Installing Typst

The books are typeset with [Typst](https://typst.app), pinned to **0.15.1** (the same version CI uses). Either:

```sh
cargo install typst-cli --version 0.15.1 --locked    # builds from crates.io, a few minutes
```

or download the release binary for your platform from the Typst releases page on GitHub and put `typst` on your `PATH`. Set `TYPST=/path/to/typst` if it is somewhere else. Only Typst's built-in fonts are used, so builds look the same everywhere.

## How it works

```text
book/template/book.typ     page style, title page, code and callout styles
book/front/preface.md      preface of the complete book and the part PDFs
book/front/using-the-pdfs.md   short note at the start of each lesson PDF
book/front/license.md      license page of every PDF
book/PRIMER_GUIDE.md       how to write a primer
xtask/src/book.rs          Markdown to Typst, assembly, compilation
xtask/src/sync.rs          checks that text code blocks match their backing files
```

`cargo xtask book` reads the Markdown with pulldown-cmark and writes one Typst file per PDF to `target/book/typ/`, then runs `typst compile` on each. Nothing in `target/book/` is meant to be edited or committed.

- **One source of truth.** Lesson text comes only from `README.md` and `primer.md`. The exercise stubs and solutions are not copied: the generated Typst calls `read()` on `src/exercises.rs` and `src/solutions.rs` at compile time. Primer code blocks are guaranteed identical to their backing files by `cargo xtask check`. README blocks are checked loosely (a README may show part of an example, or its output); `--verbose` lists the ones that differ from the file their ▶ line names.
- **Links.** A link to another lesson becomes a link inside the PDF when that lesson is in it (the part PDFs and the complete book), and a GitHub link otherwise. Links to source files always go to GitHub.
- **Edition line.** The title page names the commit the PDF was built from.

## Updating the books

Change the source, then rebuild; see the table in [CONTRIBUTING.md](../CONTRIBUTING.md#updating-the-pdf-books). In short: edit a lesson's `README.md` or `primer.md`, or its exercise code, run `cargo xtask check course/<part>/<lesson>` and `cargo xtask book course/<part>/<lesson>` to preview, and push. CI rebuilds every PDF. A new lesson package is picked up automatically, in directory order, once it has a `README.md` (and ideally a `primer.md`).

## Why Typst

- It produces good PDFs (real typesetting, a table of contents, PDF bookmarks, internal links with page numbers) and highlights Rust code out of the box.
- It is a single binary with its fonts built in, so CI needs no TeX installation and builds are reproducible. A full build of all 41 PDFs takes under a minute.
- Its `read()` function lets the book include the crates' own files when it is built.
- It is written in Rust and installs with `cargo install`, which suits this repository.

mdBook with a PDF backend depends on a headless browser or on LaTeX, and pandoc with a LaTeX engine needs a large TeX installation in CI and gives less control over the layout.

## Publishing a release

Pushing a tag that starts with `v` runs [`.github/workflows/release.yml`](../.github/workflows/release.yml). It builds every PDF from the tagged commit and attaches them to a GitHub Release of the same name, so readers can download them from the [Releases page](https://github.com/hexuria/rust-tuts/releases) without signing in.

1. Write the notes in `book/releases/<tag>.md`. Its first line is `# <release title>`; the rest becomes the release notes. Commit it to `main`.
2. Tag the commit and push the tag:

   ```sh
   git tag -a v1.1.0 -m "Rust, Validated v1.1.0"
   git push origin v1.1.0
   ```

Each release carries:

| File | What it is |
|---|---|
| `rust-tuts.pdf` | the complete book |
| `rust-tuts-part-01-basics.pdf`, `rust-tuts-part-02-advanced.pdf`, `rust-tuts-part-03-patterns.pdf` | one part each |
| `rust-tuts-all-lessons.zip` | all 37 lesson PDFs in one download |
| `basics-01-variables.pdf` and the rest | one PDF per lesson |

`sh book/release-assets.sh` collects the same files into `target/book/release/` after `cargo xtask book`, so you can look at them before tagging. Pushing the tag again after deleting it, or re-running the workflow, replaces the files on an existing release.

## License

The text of the course and the PDF books are licensed under CC BY 4.0, and the code under MIT OR Apache-2.0. [LICENSE.md](../LICENSE.md) explains which applies to what, and `book/front/license.md` is the license page printed in every PDF.
