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

You need Rust 1.88 or later, a C++ compiler, and Qt 6 with Kirigami.

- **Linux** (Ubuntu or Kubuntu 26.04), for development:

  ```bash
  sudo apt install cargo g++ qt6-base-dev qt6-declarative-dev qt6-declarative-dev-tools qml6-module-org-kde-kirigami
  ```

- **Windows**: Qt and Kirigami from [KDE Craft](https://community.kde.org/Craft)
  with MSVC 2022. `.github/workflows/build.yml` shows the exact steps.

```bash
cargo build
cargo test
```

The smoke test opens the window, draws one frame and quits. Exit code 0
means it worked:

```bash
QT_QPA_PLATFORM=offscreen target/debug/hamster --smoke-test
```

If Kirigami is not on Qt's own QML import path, as with a Craft install, set
`HAMSTER_QML_IMPORT_PATH` to the folder that holds `org/kde/kirigami`.

## Licence

GPL-3.0-or-later, as Hamster. See [COPYING](COPYING).

Hamster was written by the Project Hamster authors; this is an independent
fork.
