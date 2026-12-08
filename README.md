# Hamster for Windows

A Windows version of [HamsterProjekt](https://github.com/HamsterProjekt)'s
Hamster time tracker. It reads and writes the same Markdown files as the
desktop service's Markdown backend and the Android app, so Windows, Linux and
the phone can share one set of activities through a sync folder.

It is part of HamsterProjekt, and is not an official Project Hamster release.

**Status: proof of concept, not usable yet.** See
[docs/poc-scope.md](docs/poc-scope.md) for what is planned and why.

## How it is built

- `hamster-core`: the Markdown format, storage and reports in Rust, without
  Qt. It is a port of `src/hamster/storage/markdown.py` in
  [hamster](https://github.com/HamsterProjekt/hamster), which is the
  reference. Golden tests keep the two byte-identical.
- `hamster-win` (to come): a native executable that uses cxx-qt to run the
  Qt Quick windows of
  [hamster-kde](https://github.com/HamsterProjekt/hamster-kde), with Qt and
  Kirigami from KDE Craft.

The windows are not copied here. The build expects the `hamster-kde` checkout
at `../hamster-kde`; set `HAMSTER_KDE=` to use another path.

## Build and test

```bash
cargo build
cargo test
```

## Licence

GPL-3.0-or-later, as Hamster. See [COPYING](COPYING).

Hamster was written by the Project Hamster authors; this is an independent
fork.
