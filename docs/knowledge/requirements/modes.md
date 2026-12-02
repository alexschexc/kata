# Professional and Personal modes

## Goal

The owner can show Kata at work without the personal reading material: Professional mode (default) hides it everywhere; Personal mode shows it.

## Requirements

- R1: Kata starts in Professional mode on every launch; the mode is never saved.
- R2: `P` in the Library, or Library → Mode, switches between the two modes. `kata --personal` starts in Personal mode.
- R3: In Professional mode the built-in parallel texts are absent from the Library, plans, plan builder and search.
- R4: `m` on a Library book adds it to the Personal list, or removes it. The list is saved next to the state file.
- R5: In Professional mode a Personal-list book is absent from the Library, Search all books, the plan builder and the book menus.
- R6: In Professional mode a plan that reads the built-in texts or any Personal-list book is absent from every plan list.
- R7: Personal mode shows everything; Personal-list books are marked "Personal".
- R8: `--passage` and `--plan` open Personal mode, since they name content explicitly.

## Out of scope

- A password or lock on Personal mode.
- Hiding the content from `--dump`, `--check-plan` and `--start-day`.

## Decisions

- Switch by Library key plus CLI flag; always Professional on launch (user).
- Hidden everywhere, including search and plan builder (user).
- `m` on a Library book toggles the list, saved in state (user).
- Personal-list books follow the same rules as the built-in texts (user).
- R8 and the Out of scope lines are mine.
