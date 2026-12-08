# Windows proof of concept: scope (Rust)

Status: proposed, 2026-12-08. Replaces the Python version of this scope.

## Recommendation

Run a proof of concept of about **12 to 16 working days** (an estimate). It
should answer one question: **can a Rust core, bridged with cxx-qt, drive
the existing hamster-kde Qt Quick windows natively on Windows 11, without
changing anything on Linux?**

- Rust does the Markdown storage, the fact parser, the methods the windows
  call, and the report export.
- The QML in `hamster-kde/app/qml` stays one codebase for Linux and Windows.
- On Linux, Python and D-Bus stay as they are.

Installers, SQLite, the GTK windows, the Plasma widget and the MCP server on
Windows are out of scope.

## Situation, complication, resolution

- **Situation.** The windows reach the rest of the program through three
  objects that the Python launcher (`hamster-kde/app/hamster-kde:470-472`)
  gives to QML:
  - `bus`: `HamsterBus`, 18 service methods and three change signals.
  - `settings`: the storage folder, the day start, report export, the Plasma
    widget and the assistants.
  - `app`: opens the edit, overview and preferences windows.

  The Markdown format has been implemented twice already: the reference in
  Python (`hamster/src/hamster/storage/markdown.py`) and a port in Kotlin
  (`hamster-android`, about 980 lines in `format/` and `store/`). A
  generator, `hamster-android/tools/generate_golden.py`, writes golden data
  (`golden.json`: parsed, formatted, months, indexes) that the port is tested
  against.
- **Complication.** On Windows, the Python stack needs PyQt6 and Kirigami
  from pip, which is unproven. It's also awkward to ship: it has to be frozen
  into an executable, with Kirigami taken from somewhere else. D-Bus isn't
  available either.
- **Resolution.** Build a native Rust executable against Qt and Kirigami from
  KDE Craft, KDE's own way of building for Windows. It gives QML the same
  three objects, backed by a Rust core with no D-Bus. Golden tests keep it
  byte-identical with the reference.

```mermaid
flowchart LR
  qml[Qt Quick windows<br/>hamster-kde/app/qml<br/>one codebase]
  subgraph linux[Linux: unchanged]
    py[Python launcher<br/>bus · settings · app] --> dbus[D-Bus] --> svc[hamster-service] --> st1[(SQLite or Markdown)]
  end
  subgraph win[Windows: new]
    rs[Rust executable · cxx-qt<br/>bus · settings · app] --> core[hamster-core crate<br/>format, storage, reports] --> md[(Markdown files)]
    tray[Tray icon<br/>Qt.labs.platform]
  end
  qml --> py
  qml --> rs
  md <-.sync: OneDrive / Syncthing.-> android[hamster-android]
  gold[golden.json<br/>from markdown.py] -.tests.-> core
  gold -.tests.-> android
```

## What the proof of concept must answer

| # | Question | How we find out |
|---|---|---|
| Q1 | Do cxx-qt and Kirigami from Craft build and run together with MSVC? | Day 1 to 2 spike: an empty Kirigami window from Rust on `windows-latest` and on a Windows 11 machine |
| Q2 | Can the Rust core match the reference byte for byte? | `cargo test` passes against `golden.json` on Linux and Windows |
| Q3 | Do the existing QML windows work, unchanged, against the Rust objects? | Overview, Edit and Preferences work on Windows. QML changes are limited to hiding Linux-only sections |
| Q4 | Can Windows and Android share a sync folder? | A manual round trip through OneDrive: add on Windows, see on Android, edit on Android, see on Windows |
| Q5 | What does the rest cost? | A sized backlog for a release (installer, signing, MCP, update path) |

**Q1 is a gate.** If cxx-qt and Craft's Kirigami can't be made to work in
two days, stop. Fall back to the Python approach (PyQt6 with an in-process
backend) or to Qt Quick Controls without Kirigami. Then decide again.

## Work packages

### WP0: build spike (1 to 2 days, gate)

1. Install Qt 6 and Kirigami with KDE Craft, using the MSVC toolchain.
2. Create a cxx-qt crate that opens an empty `Kirigami.ApplicationWindow`
   and exposes one `QObject` with a property and a method.
3. Do the same build in a GitHub Actions job on `windows-latest`. Cache the
   Craft output, which is large.

Exit: the window opens on Windows 11 and the CI job is green. Record the Qt,
Kirigami and cxx-qt versions.

**Status (2026-12-08): CI green on Linux and Windows. Still open: the
window on a real Windows 11 desktop (D4).**

- Linux: on Kubuntu 26.04 with Qt 6.10.2, Kirigami 6.24.0, cxx-qt 0.10.0
  and Rust 1.99, the spike builds. `--smoke-test` exits 0: the Kirigami
  window loads, calls Rust and draws a frame. With a broken QML import it
  exits 1 at once, as it should.
- Windows: the `windows` job in `.github/workflows/build.yml` builds the
  same crate on `windows-2025` and passes the smoke test with the windows
  platform and the software renderer. Versions: Qt 6.12.0 and Kirigami
  6.32.0 from Craft's binary cache 26.10 (`windows-cl-msvc2022-x86_64`,
  RelWithDebInfo), cxx-qt 0.10.0, MSVC toolset 14.44. `windeployqt` makes
  a runnable folder of 71 MB, uploaded as the `hamster-windows-spike`
  artifact. That first folder lacked Kirigami's own libraries
  (`Kirigami.dll` and others), which windeployqt does not copy; the
  smoke test missed it because Craft was on PATH. CI now adds them and
  runs the smoke test on the folder alone.
- CI cost: the saved Craft install is 891 MB in the Actions cache. With
  the cache, the Windows job should take about five minutes; the Rust
  build alone took four. A run with the cache has not been timed yet.
  Without the cache, Craft takes 7 minutes to over an hour, depending on
  the files.kde.org mirror the runner is sent to.
- What it took on the runner (all in the workflow and
  `.github/craftenv.ps1`):
  - Craft and its blueprints come from KDE's GitHub mirrors, because
    invent.kde.org answers GitHub's runners with 403.
  - `ANDROID_SDK_ROOT` and `ANDROID_NDK` are removed before the Craft
    bootstrap. Otherwise Craft assumes an Android build, picks
    MinSizeRel, misses the binary cache and compiles everything.
  - LLVM is skipped (`libs/llvm.ignored=True`). Qt Tools wants it only for
    qdoc and lupdate, and it is a 612 MB download.
  - `craftenv.ps1` is loaded through a wrapper, because it clears the
    console and changes folder, which a CI step cannot use.
- Choices made:
  - `QGuiApplication`, not `QApplication`.
  - cxx-qt-build without `link_qt_object_files`, which needs mold, lld or
    gold on Linux and wasn't needed.

### WP1: line endings in the Python reference (half a day)

`storage/markdown.py:311` opens the temporary file with
`open(tmp_path, "w", encoding="utf-8")`. On Windows that writes CRLF. Pass
`newline="\n"` so that the reference writes the same bytes on every
platform. It's a small fix useful to everyone, so it goes in its own commit
and can be offered upstream.

Exit: `test_markdown_storage.py` passes. The `hamster-android` golden test
still passes.

### WP2: `hamster-core` crate (5 to 7 days)

This is a pure Rust library with no Qt in it. It's the third implementation
of the format, held to the same rules as the Kotlin one.

1. **Format.** Parse and format facts in the
   `activity@category, description, #tag` syntax. This includes Hamster's day
   start (a "day" runs from `dayStart` to `dayStart`) and month files. Lines
   that aren't facts are kept exactly as they are. Port this from
   `markdown.py`, `lib/fact.py`, `lib/parsing.py` and the parts of
   `lib/datetime.py` the format uses. The Kotlin files `Fact.kt`,
   `TimeRange.kt`, `MonthFile.kt` and `ActivityIndex.kt` are a second
   reference with a similar structure.
2. **Storage.**
   - Read and write the files with an atomic replace: write a temporary file,
     then rename it.
   - On Windows, retry when another process (OneDrive, antivirus, an editor)
     holds the file.
   - Detect changes from outside by the file's modification time and size, as
     `_signature` does.
3. **Queries and changes.** Cover what the windows need:
   - Facts by day range and search, the running fact, stopping.
   - Activities, categories and tags, including add, rename and remove.

   The Android store has only suggestions, not activity or category editing.
   This part has no Kotlin template and is ported from `storage.py` and
   `markdown.py`.
4. **Golden tests.**
   - Add an output path to `generate_golden.py`, so the same corpus writes a
     `golden.json` for the crate as well.
   - A `cargo test` checks `parsed`, `formatted`, `months` and `indexes`.
   - The rule in `.claude/CLAUDE.md` gains a step: after a format change, run
     the golden test in Rust too.

Exit: `cargo test` is green on Linux and Windows. Files written by the crate
are byte-identical to those written by `markdown.py` for the whole corpus.

Suggested libraries: `jiff` or `chrono` for dates, `regex`, `serde_json`.
All have MIT or Apache-2.0 licences, which are compatible with GPL-3.0.

### WP3: Qt bridge (3 to 4 days)

A cxx-qt crate, `hamster-win`, gives QML the same three context objects that
the Python launcher gives.

1. **`bus`.** Uses the same contract as `hamsterbus.py`:
   - `call(member, signature, arguments)` → `finished(id, json)` or
     `failed(id, message)`, plus `factsChanged`, `activitiesChanged` and
     `tagsChanged`, and the `registered` and `storageProblem` properties.
   - It answers the 18 methods: `AddActivity`, `AddCategory`, `AddFactJSON`,
     `CheckFact`, `GetActivities`, `GetCategories`, `GetCategoryActivities`,
     `GetFactJSON`, `GetFactsJSON`, `GetTags`, `RemoveActivity`,
     `RemoveCategory`, `RemoveFact`, `SetTagsAutocomplete`, `StopTracking`,
     `UpdateActivity`, `UpdateCategory`, `UpdateFactJSON`.
   - The JSON shapes are the ones `hamster-service` returns. A test on Linux
     calls the real service and `hamster-win` on the same folder and compares
     the answers.
2. **`settings`.** Provides `dayStartMinutes`, `storageDirectory`,
   `storageConfigurable`, `storageIsDefault`, `writable`,
   `changeStorageDirectory`, `reportFolder`, `reportName` and
   `exportReport`. Values are stored with `QSettings` under the organization
   `HamsterProjekt` and the application `Hamster`.
   - The default folder is `%LOCALAPPDATA%\hamster\markdown`, or a OneDrive
     folder chosen in Preferences.
   - `widget`, `assistants` and `mcpCommand` report "not available".
3. **`app`.** Provides `edit(id)`, `overview()` and `preferences()`, opening
   the same QML files.
4. **Outside changes.** A `QFileSystemWatcher` on the folder and a reload
   when a window gains focus, so that changes synced from Android appear.
5. **QML (in `hamster-kde`, its own pull request there).** Hide the Plasma-widget, assistant and service
   warning sections when `settings` says they aren't available. Linux
   behaviour stays the same, and `make test-all` must stay green.

Exit: the windows work on Windows 11 for daily tracking. QML differences
between the platforms are limited to the hidden sections.

### WP4: report export (2 days)

Port `hamster-kde/app/reports.py` (320 lines) into `hamster-core`: HTML from
`report_template.html`, TSV, XML and iCal. Compare the output byte for byte
with the Python output on the same facts.

Exit: the four formats match the Python output.

### WP5: tray icon and running it (1 to 2 days)

1. Add a `SystemTrayIcon` from `Qt.labs.platform`, in QML, with no new Rust.
   The tooltip shows the current activity. The menu has start from recent
   activities, stop, overview and preferences. Use the symbolic icons from
   `.github`.
2. Write `build-windows.ps1`: build with Craft and cargo, then run
   `windeployqt` to put a runnable folder in `dist/`.

Exit: on a clean Windows 11 machine, the folder from `dist/` starts and
tracks time from the tray.

## Estimate

| Work package | Days |
|---|---|
| WP0 Build spike (gate) | 1 to 2 |
| WP1 Line endings in Python | 0.5 |
| WP2 `hamster-core` | 5 to 7 |
| WP3 Qt bridge | 3 to 4 |
| WP4 Reports | 2 |
| WP5 Tray and run script | 1 to 2 |
| **Total** | **12.5 to 17.5** |

These are my estimates, made without a Windows machine and without having
built cxx-qt against Craft. Check them again after WP0.

## Out of scope

| Item | Why |
|---|---|
| Installer (MSIX, winget) and code signing | `windeployqt` output is enough to answer Q1 to Q4. Size it in Q5 |
| SQLite on Windows | Markdown alone answers the question, and it syncs with Android |
| GTK windows, Plasma widget | Not available on Windows, or a poor fit |
| `hamster-mcp` on Windows | It would need a Rust MCP server, or the Python one on top of `hamster-core`. It also needs a decision on two processes writing the same files |
| Rust on Linux, or replacing the Kotlin format with `hamster-core` (UniFFI) | Possible later, if the core proves itself. Not part of this proof of concept |

## Compatibility check against `.claude/CLAUDE.md`

| Rule | Effect |
|---|---|
| SQLite stays the default | Unchanged on Linux. Windows uses Markdown only. **Your decision** (D1) |
| No changes to the data model, D-Bus methods or input syntax | Kept. The bridge gives the same methods and JSON, and adds none |
| GTK windows stay as they are | Kept, not touched |
| Markdown byte-identical across readers and writers | Kept by the golden tests. Readers and writers to keep in step go from two to three (D2) |
| `io.github.HamsterProjekt.*` names | `QSettings` uses `HamsterProjekt` and `Hamster`. The Windows application id is `io.github.HamsterProjekt.Hamster` |

## What becomes easier, and what becomes harder

- **Easier.**
  - A native Windows executable, packaged with `windeployqt`, which can later
    become an MSIX package or a winget entry.
  - Kirigami comes from KDE's own Windows builds.
  - One QML codebase for both desktops.
- **Harder.**
  - Every format change must reach three implementations: Python, Kotlin and
    Rust.
  - A fourth language, with its own CI, Dependabot updates and review skills.
  - A large Craft build in CI.

## Risks and assumptions

| Risk or assumption | Confidence | Mitigation |
|---|---|---|
| cxx-qt works with the Qt and Kirigami versions Craft builds on MSVC | **High**. Builds and draws a frame in CI with Qt 6.12.0, Kirigami 6.32.0, cxx-qt 0.10.0 | Confirm on a Windows 11 desktop (D4) |
| The existing QML depends only on `bus`, `settings` and `app`, with no Python-specific behaviour | Medium. Checked by grepping the context properties only | WP3 runs the QML against the Rust objects on Linux first |
| The Rust core can reproduce the JSON shapes of `hamster-service` | Medium | Compare against the real service on the same files (WP3.1) |
| Activity and category editing in Markdown has no Kotlin template | Known | Port from `markdown.py`. That's included in the 5 to 7 days |
| OneDrive creates conflict copies when two devices write at once | Medium | Observe it in Q4 only. A real fix is out of scope |
| A Craft build takes a long time in CI | Medium | Cache it. If it's still too slow, build Craft packages in a separate scheduled job |

## Decisions needed from you

- **D1.** Is Markdown the only storage on Windows? Recommended: yes.
- **D2. Decided 2026-12-08: accepted.** The format gets a third
  implementation (Rust), held to the reference by the golden tests. This is
  the main long-term cost of choosing Rust.
- **D3. Decided 2026-12-08: a new repository, `hamster-windows`.** It holds
  the `hamster-core` and `hamster-win` crates. The QML is not copied: the
  build reads it from a sibling checkout at `../hamster-kde` (override with
  `HAMSTER_KDE=`), the same way `hamster-kde` finds `../hamster`. CI checks
  out both repositories. It is on GitHub as
  `HamsterProjekt/hamster-windows`.
- **D4. Decided 2026-12-08: a Windows 11 machine is available** for what
  CI cannot check: the window on a real desktop (WP0's exit), and WP3 and
  WP5, which need a person at a screen. CI covers WP0 to WP2 and WP4.
- **D5.** Should the WP1 fix be offered upstream to `projecthamster/hamster`
  later?

## Where the work goes

- `hamster`: branch `fix/markdown-line-endings` (WP1), one pull request.
- `hamster-android`: the output-path option for `generate_golden.py`, in a
  small pull request of its own.
- `hamster-kde`: branch `feat/qml-platform-sections` (WP3.5: hide the
  Linux-only sections when `settings` says they aren't available), one small
  pull request.
- `hamster-windows`: WP0 and WP2 to WP5, through pull requests as in the
  other repositories.
- Nothing is pushed and no pull request is opened without your go-ahead.
