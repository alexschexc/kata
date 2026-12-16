# Changelog

Kata is a terminal reader. Before 1.0.0 a MINOR release may change things you
use; when it does, the entry says so under "Upgrade steps". A PATCH release
never breaks anything.

## [Unreleased]

## [0.5.1] - 2026-12-16

No code changed. The 0.5.0 tag was cut before the binaries were built, so it had
no downloads. This release is the same program with the binaries attached.

### Changed

- The README says more plainly how EPUB books are shown.

## [0.5.0] - 2026-12-02

### Upgrade steps

- Kata now opens in Professional mode, which hides the built-in parallel texts.
  Press `P` in the Library, or run `kata --personal`, to see them as before.

### Added

- Professional and Personal modes. Kata starts in Professional mode every launch,
  which hides the built-in parallel texts, every book on the Personal list and
  the reading plans that cover them, in the Library, Reading plans, plan builder
  and Search all books. `P` in the Library (or Library → Mode) switches to
  Personal mode; `kata --personal` starts there. `m` on a Library book adds or
  removes it from the Personal list, which is saved next to the state file.
- Ctrl+R checks the ingest folder for new or changed EPUBs while Kata is open,
  from the Library or from any reader. It runs in the background, so you keep
  reading; a line on the screen says when it starts and what it found, and the
  Library lists the new books straight away.

### Changed

- The README no longer describes the built-in texts by name.

## [0.4.1] - 2026-10-26

### Changed

- Reading a plan day from a converted book now works like a Bible plan day.
  The day's text is one continuous buffer, and reaching the bottom, at the
  "end of today's reading" marker, is the end of that day. `H`, `L` and `t`
  no longer jump between chapters there, and `/` searches only that day.

### Added

- Where you stop in a plan day is remembered for each plan, day and item, so
  reopening it returns you to the same place. Free reading of the same book
  keeps its own position.

## [0.4.0] - 2026-10-20

Kata is now written in Rust. Output for every reference, plan and command line
matches the last Zig release (0.3.1) byte for byte, and your saved progress,
plans and converted books carry over without any step.

### Added

- Themes. Library, then `Theme`, switches between Ethereal (the default),
  Aetheria and Sedate. The choice is saved. `KATA_THEME=sedate kata` picks one
  for a single run.

### Changed

- The macOS build links `libiconv` as well as `libSystem`; both ship with
  macOS.
- `kata --help` no longer says "Zig prototype".
- Decoding JPEG images, ingesting large books and similar heavy work can take
  a little longer than before. Nothing changes in the result.
