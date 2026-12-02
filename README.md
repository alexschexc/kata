# Kata

Kata is a terminal reader written in Rust. It shows parallel texts side by side, keeps daily reading plans, and displays your own EPUB books. It is one self-contained executable: no network, Python, or other runtime is needed.

Status: beta. Linux is tested locally. The macOS (Apple silicon) and Windows (x64) builds are built and smoke-tested on native CI runners (GitHub Actions), not yet by hand on real machines.

## What it does

- **Modes.** Kata starts in Professional mode every launch. Personal mode (Library → Mode, or `P`) additionally shows the built-in parallel-text collection and every book on your Personal list, together with the reading plans that cover them. In Professional mode these are hidden everywhere: Library, Reading plans, plan builder and search. `m` on a Library book adds it to, or removes it from, the Personal list, which is saved. `kata --personal` starts in Personal mode.
- **Parallel text reading.** A built-in collection of source texts is embedded in the binary and shown in three columns, with linked or independent scrolling (Personal mode).
- **Reading plans.** Built-in plans plus custom JSON plans. Every plan visible in the current mode is listed under Library → Reading plans with what it covers; you can also reach plans from each book. Each plan keeps its own progress, you can import progress from a print reading plan by choosing a day, and `c` marks the day complete from inside any plan reading. Plans you no longer want can be removed with `x`; their saved progress is kept.
- **Plan builder.** Build a plan from any converted book (or, in Personal mode, from the built-in collection too), with presets or a custom length. Plans can run two streams in parallel.
- **Your own books.** Point Kata at a folder of EPUBs; it converts them to a readable format and lists them in the Library. Verse numbers, page labels, code blocks, tables, footnotes and figures are kept.
- **Menu filter.** In any menu, such as the Library, `/` filters the list as you type. On the Library it matches title and author.
- **Search.** `/` searches the focused translation, or the open book, with highlighted matches and a results panel. Library → "Search all books" searches every converted book.
- **Inline images.** Book figures display with the Kitty graphics protocol or Sixel when the terminal supports them; otherwise a placeholder is shown, and `i` opens the image in your system viewer. `KATA_IMAGES=off` disables the terminal query.
- **Colour.** Kata uses 24-bit colour. macOS Terminal.app does not support it, so Kata detects it (`TERM_PROGRAM=Apple_Terminal`) and switches to the 256-colour palette. `KATA_COLORS=256` or `KATA_COLORS=truecolor` forces either mode.

## Install and run

Download the build for your system from the GitLab release page.

- **Linux (x86-64):** the static `kata` binary. Put it on your `PATH` and run `kata`.
- **macOS (Apple silicon):** run the `kata` binary from a terminal. It is not Developer ID signed or notarized, so macOS download policies may block it until you allow it.
- **Windows (x64):** run `kata.exe` in a terminal.

Themes: Library → Theme switches between Ethereal (default), Aetheria and Sedate; `KATA_THEME` overrides it for one run.

From source (Rust toolchain pinned in `rust/rust-toolchain.toml`):

```sh
cd rust
cargo build --release --locked   # rust/target/release/kata
cargo test --locked
```

Cross-builds for the shipping targets: `scripts/rust-cross-build.sh`. The PTY tests in `tests/` run against the built binary (`rust/target/release/kata`, or `KATA_BIN`).

`scripts/install-local.sh` builds the static Rust release (musl) into a scratch directory, smoke-tests it, and replaces `~/.local/bin/kata`.

The earlier Zig implementation is preserved at tag `V0.3.1`.

## Using it

Run `kata` to open the **Library**: Reading plans, your converted books, Search all books, Theme, Mode and Ingest folders. Each book has its own menu for reading and its plans. The default colors follow the Omarchy Ethereal theme; Library → Theme switches palettes.

| Keys | Action |
| --- | --- |
| `j` / `k`, `↓` / `↑` | Scroll |
| `Ctrl-d` / `Ctrl-u` | Half page |
| `g` / `G` | Start / end |
| `h` / `l`, `←` / `→`, `Tab` | Focus another column |
| `s` | Linked / independent scrolling |
| `1` `2` `3` | Show or hide a column (parallel text, Personal mode) |
| `H` / `L`, `Shift+←` / `Shift+→` | Previous / next chapter |
| `o` | Pick a place to read (parallel text, Personal mode) |
| `p` / `d` | Pick a plan / pick a plan day |
| `c`, then `y` | Mark today complete (in any plan reading) |
| `P` in the Library | Switch between Professional and Personal mode |
| `m` on a Library book | Add or remove the book on the Personal list |
| `/` | Search; `Enter` runs it, `r` focuses results, `n` / `N` next / previous, `x` closes |
| `/` in a menu | Filter the list; `Enter` keeps it, `Esc` clears it |
| `x` in Reading plans | Remove the selected plan (`y` confirms) |
| `m` | Back to the Library (in the Library: Personal list, see above) |
| `q`, `Ctrl-c` | Save and quit |

In a book: `j`/`k` scroll, `H`/`L` change chapter, `t` opens the chapter list, `/` searches the book, `i` opens an image, `m` returns to the Library.

## Your own EPUBs

On first launch Kata asks for two folders. Absolute paths are required, `~/` is expanded, and nothing is guessed. Press Tab in the prompt to browse for a folder.

- **Ingest folder:** where Kata reads `.epub` files. It never writes here.
- **Library folder:** where converted books and their images are stored.

Your choice is saved in `<config>/kata/folders.json` (normally `~/.config/kata/folders.json`) and can be changed from the last Library entry. At startup only new or changed EPUBs are converted. A manifest records each file's size, modification time and SHA-256 together with the converter version. Converted books whose EPUB was removed are kept and reported, never deleted. DRM-protected EPUBs are refused.

```sh
kata ingest                  # convert new/changed EPUBs, print a per-book report
kata ingest --force          # reconvert everything
kata ingest --ingest-dir P --library-dir P          # use these folders for this run only
kata ingest --ingest-dir P --library-dir P --save   # ...and remember them
```

Inside the app, Ctrl+R runs the same check in the background (Library or any reader).

## Other commands

```sh
kata --passage 'John:1:1-3' --dump   # plain text, no state written (Personal mode content)
kata --plan config/my-plan.json      # use a custom JSON plan
kata --check-plan                    # print the complete plan cycle
kata --start-day N [--confirm]       # preview, or save, importing progress up to day N
kata --state PATH                    # isolated state (separate progress files)
kata --detect-graphics               # report inline-image support
kata --licenses                      # embedded text credits and license notices
```

Custom plans are JSON files found in `config/` of the current directory and in `$XDG_CONFIG_HOME/kata/plans/`.

## Known limits

- Verse numbers in the parallel texts are matched by label; there is no curated map for differently divided verses.
- Running headers and footers are not stripped from converted books (this affects PDF-derived EPUBs).
- SVG, GIF and WebP images, and interlaced (Adam7) PNGs, are not supported.
- Custom plans are JSON files or come from the plan builder; there is no general in-app plan editor.
- Position is saved on normal exit; `SIGKILL` cannot save unsaved navigation.
- Full emoji and grapheme-cluster rendering is not claimed.

## More

- [PROTOTYPE.md](PROTOTYPE.md): detailed behaviour, state files and verification notes
- [docs/ingest-plan.md](docs/ingest-plan.md): EPUB conversion design and status
- [PACKAGING.md](PACKAGING.md): provenance and cross-platform notes

License: [LICENSE](LICENSE) (MIT No Attribution). Embedded source text credits: `kata --licenses`.
