# Modified libraries

These are two crates from egui 0.38.0, changed so that right-to-left text (Arabic, Hebrew) and
combining characters (Thai, Hindi) are drawn correctly.
Original: https://github.com/emilk/egui (MIT OR Apache-2.0; the license texts are in each folder).
Benchmarks and assets were left out.

- `epaint`: line layout for bidirectional text (UAX #9, unicode-bidi), one cursor position per character,
  right alignment (`LayoutJob::rtl_fill`), line breaks at U+200B;
  a font's line gap is split above and below the text and limited (`font_face.rs`, `styled_metrics`)
- `egui`: painting the selection in right-to-left text (`text_selection/visuals.rs`)

When upgrading egui, reapply these changes to the new version. If upstream supports bidirectional text by then,
delete this folder and the `[patch.crates-io]` section in `Cargo.toml` instead.
