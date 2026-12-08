// SPDX-License-Identifier: GPL-3.0-or-later
//! Hamster's Markdown storage, fact parser and reports, without Qt.
//!
//! A port of the Markdown backend of HamsterProjekt/hamster
//! (`src/hamster/storage/markdown.py`), which is the reference. The files
//! this crate writes must be byte-identical with the ones the reference
//! writes; the golden tests check that.
