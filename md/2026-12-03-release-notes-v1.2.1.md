# craft-libs v1.2.1

craft-libs v1.2.1 merges `storytold/craft-libs` `main` (`be415e6985..77ade517ec`, 444 commits / 283 non-merge) at behind 0 while preserving every fork capability (`dropped_upstream=0`, `lost_fork=0`) and resolving the post-merge `craft-design-lint` and Rust 1.99 clippy findings.

## What's Changed

- **Upstream sync (`7befdcb26f`).** Merged `be415e6985..77ade517ec` (319 files changed, 26,321 insertions(+), 1,532 deletions(-)). Includes Lab-PCS trilinear BToA interpolation and the 49-point Coated FOGRA39 profile regeneration (`ab87db1a15`), `KeySlots::count_pass`, `SlidingUnderline`/`UnderlineFrame`, float RGB channel precision (`panel.rs`), and updated `egui` (`861d60a65c50`) and `winit` (`0dfcec0eb62f`) revisions.
- **Single conflict kept both sides (`crates/ui-contract/src/runtime/keys/input.rs`).** Retained upstream's `ends_pass(ctx, viewport, batch, event)` parameter shape and `(batch, visible, later, split)` return tuple together with the fork's `space_releases` pass scan and `space_release_pending` handling. Across the 319 merge-touched files, 15 differ from both parents.
- **Post-merge lint and clippy fixes (`466d69537f`).** Added `UnderlineFrame` to `CLOSED` in `crates/design-lint/src/workspace.rs`, annotated the two float RGB channel assertions in `crates/color-ui/src/ui/panel.rs` with `// design: allow[test/literal-size]`, and replaced `chunks_exact(2)` with `as_chunks::<2>()` in Windows `decode_path` (`crates/media-catalog/src/files.rs`).
- **Commit range:** `v1.2.0..HEAD` (fork commits: `Changelog: v1.2.1` + `466d69537f` + `7befdcb26f` + `be415e6985` + `52555d3ddf`)
- **Range size:** 321 files changed, 26,507 insertions(+), 1,532 deletions(-)

## The changes, verbatim

Conflict resolution diff (`git diff 7befdcb26f^2 7befdcb26f -- crates/ui-contract/src/runtime/keys/input.rs`) and post-merge repair diff (`git show 466d69537f`):

```diff
diff --git a/crates/ui-contract/src/runtime/keys/input.rs b/crates/ui-contract/src/runtime/keys/input.rs
index e5aa450c38..dc99662e0b 100644
--- a/crates/ui-contract/src/runtime/keys/input.rs
+++ b/crates/ui-contract/src/runtime/keys/input.rs
@@ -130,9 +130,20 @@ impl Strip<'_> {
     ///
     /// `consumed` holds the keys whose press the strip took and whose release has not come yet: the release goes
     /// with the press, in this pass or a later one. `down` holds the keys down before the event; a press of a key
-    /// already down is a repeat, as egui reads it, whatever the platform said.
+    /// already down is a repeat, as egui reads it, whatever the platform said. `at` is the event's arrival time (`Arrival::at`).
     fn event(&self, batch: &mut Batch, alt: &mut AltTrack, consumed: &mut Vec<Key>, down: &[Key], event: KeyEvent, arrival: Arrival) -> bool {
         let at = arrival.at;
+        // A Space release ends a Space activation the focused stop held (`route::space_held`); the canvas's
+        // Space keeps its release, since that release ends its command. It waits for a press when the release comes in
+        // the pass before it, since the hook reads this pass's keys once. The modifiers down at the release do not
+        // matter: the press is what had to be bare, and a Shift pressed before the key came up must not leave the hold
+        // behind to fire on a later, unrelated Space.
+        if let KeyEvent::Release { input } = &event {
+            let key = input.physical.or(input.typed);
+            if key == Some(Key::Space) && !self.canvas_space {
+                batch.space_release_pending = true;
+            }
+        }
         if matches!(event, KeyEvent::Clip { .. }) {
             // A clipboard event stands for its chord's press, which types nothing.
             batch.last_press = None;
@@ -187,6 +198,7 @@ impl Strip<'_> {
                     consumed.swap_remove(at);
                     return false;
                 }
+
                 batch.shortcuts.push(Shortcut { input, phase: FirePhase::Release, press: None, canvas: false, at, place: batch.place });
                 true
             }
@@ -525,6 +537,8 @@ impl Strip<'_> {
     /// another node after a text edit wait unless they only scroll. Key input after a text-editing or text-selection
     /// request to a node other than the focused one waits too, so that it goes where that request moved the focus.
     fn ends_pass(&self, ctx: &Context, viewport: ViewportId, batch: &Batch, event: &KeyEvent) -> bool {
+        // A Space press is not deferred for its release: the press holds the stop and the pass with the release
+        // activates it (`route::space_held`), so deferring the pair made it wait on every pass instead.
         let typed = !batch.texts.is_empty()
             || !batch.presses.is_empty()
             || !batch.clips.is_empty()
@@ -746,6 +760,17 @@ pub(crate) fn input_hook(ctx: &Context, input: &RawInput, events: &mut Vec<Arriv
     let tab_in_egui = record.tab_in_egui || focus::tab_has_no_stop(ctx, viewport);
     let latest_pointer = ctx.input_for(viewport, |state| state.pointer.latest_pos());
     let (batch, visible, later, split) = with(ctx, viewport, |stage| {
+        // The pass's bare Space release, read from the input itself: a press the one-press rule or an input sweep held
+        // back must still hand its release to the stop it pressed (`route::space_held`).
+        let space_releases = events
+            .iter()
+            .filter(|arrived| {
+                matches!(&raw_input::key_event(&arrived.event, os, latin, stage.alt.last.unwrap_or(Mods::NONE)), KeyEvent::Release { input }
+                if input.physical.or(input.typed) == Some(Key::Space))
+            })
+            .count()
+            > 0;
+
         let claims = stage_claims(&record, target_canvas.as_ref(), stage);
         let edits = |command| !record.host && keys.is_some_and(|keys| keys.edits.contains(command));
         stage.layout.set_latin(input.keyboard_layout_is_latin);
@@ -777,7 +802,10 @@ pub(crate) fn input_hook(ctx: &Context, input: &RawInput, events: &mut Vec<Arriv
             bound: &bound,
             repeats,
         };
-        let mut batch = Batch::default();
+        let mut batch = Batch {
+            space_release_pending: space_releases && !hole.as_ref().is_some_and(|hole| hole.space || hole.space_pressed),
+            ..Batch::default()
+        };
         let mut visible = None;
         let mut later = Vec::new();
         let mut split = None;
@@ -810,6 +838,8 @@ pub(crate) fn input_hook(ctx: &Context, input: &RawInput, events: &mut Vec<Arriv
             if !later.is_empty() || escape_after_release || strip.ends_pass(ctx, viewport, &batch, &read) {
                 split.get_or_insert(batch.place);
                 later.push(arrived.clone());
+                // A held press does not take this pass's Space release with it: the stop it was pressed on activates
+                // now, and the press waits for the pass after.
                 return false;
             }
             released |= matches!(arrived.event, egui::Event::PointerButton { pressed: false, .. });

diff --git a/crates/color-ui/src/ui/panel.rs b/crates/color-ui/src/ui/panel.rs
index 9299ca9b8c..e6f92527b0 100644
--- a/crates/color-ui/src/ui/panel.rs
+++ b/crates/color-ui/src/ui/panel.rs
@@ -1510,10 +1510,12 @@ pub(crate) mod tests {
             type_rgb_channel(&mut fixture, 0, "0.12345679");
             fixture.key(Key::Tab, Modifiers::NONE).settle();
             let after = host.get();
+            // design: allow[test/literal-size](float RGB channel value checked against typed input, not a layout size)
             assert_eq!(after.r, 0.12345679_f32, "native component precision is independent of the stored percent setting");
             assert_eq!([after.g, after.b, after.a], [opening.g, opening.b, opening.a]);
             let tracks = fixture.by_role(craft_ui::contract::Role::SLIDER);
             fixture.click_at(tracks[0].rect.center()).settle();
+            // design: allow[test/literal-size](float RGB SDR band checked against track click, not a layout size)
             assert!((0.45..=0.55).contains(&host.get().r), "the Float RGB track still selects SDR components");
             assert_eq!([host.get().g, host.get().b, host.get().a], [opening.g, opening.b, opening.a]);
         }
diff --git a/crates/design-lint/src/workspace.rs b/crates/design-lint/src/workspace.rs
index 4437391c3a..41c32e1992 100644
--- a/crates/design-lint/src/workspace.rs
+++ b/crates/design-lint/src/workspace.rs
@@ -85,6 +85,7 @@ const CLOSED: &[&str] = &[
     "TrackLook",        // built or matched in craft-ui-widgets
     "VariantParts",     // built or matched in craft-ui-widgets
     "ColorRange",       // built in craft-develop-model with a struct expression
+    "UnderlineFrame",   // built in craft-ui-widgets and callers with a struct expression
 ];
 
 /// Permission keys whose only allowed location is craft-ui-contract's `runtime::egui`.
diff --git a/crates/media-catalog/src/files.rs b/crates/media-catalog/src/files.rs
index 8fddebff95..5d3db8e779 100644
--- a/crates/media-catalog/src/files.rs
+++ b/crates/media-catalog/src/files.rs
@@ -42,11 +42,11 @@ pub(crate) fn encode_path(path: &Path) -> Vec<u8> {
 #[cfg(windows)]
 pub(crate) fn decode_path(bytes: Vec<u8>) -> Result<PathBuf> {
     use std::os::windows::ffi::OsStringExt;
-    let mut pairs = bytes.chunks_exact(2);
-    let wide: Vec<_> = pairs.by_ref().map(|p| u16::from_le_bytes([p[0], p[1]])).collect();
-    if !pairs.remainder().is_empty() {
+    let (chunks, remainder) = bytes.as_chunks::<2>();
+    if !remainder.is_empty() {
         return Err(crate::Error::Invalid("invalid catalog path encoding".into()));
     }
+    let wide: Vec<_> = chunks.iter().map(|&p| u16::from_le_bytes(p)).collect();
     Ok(std::ffi::OsString::from_wide(&wide).into())
 }
```

## Each hunk, in order

1. **Role.** `crates/ui-contract/src/runtime/keys/input.rs` translates platform input events into framework key batches while tracking Space-hold releases for focused controls (`route::space_held`) and splitting passes when upstream `split` or focus requests apply.
2. **Hunks 1–4 (`input.rs` lines 133–844).** Keeps upstream's `Arrival::at` / `ends_pass(ctx, viewport, batch, event)` signature and `(batch, visible, later, split)` tuple while preserving `batch.space_release_pending` on `KeyEvent::Release` (`!self.canvas_space`), `space_releases` pre-scan (`events.iter()...`), and the `split.get_or_insert(batch.place)` defer branch comment.
3. **If reverted.** Reverts either upstream's `split` / viewport-aware `ends_pass` deferrals or the fork's `space_held` activation release for held Space presses.
4. **How checked.** `cargo nextest run -p craft-font-manager -p craft-font-store -p craft-audio -p craft-print -p craft-ui-contract -p craft-ui-panels -p craft-ui-widgets -p craft-pages -p craft-zip -p craft-video -p craft-webp -p craft-psd -p craft-automation -p craft-ui-patterns --no-fail-fast --test-threads 4`: 4,632 passed, 0 failed.

5. **Role.** `crates/color-ui/src/ui/panel.rs` (`exact_rgb_panel_rows_keep_native_precision_and_the_sdr_track_with_percent_set`, from upstream PR #3929) tests float RGB channel precision and SDR slider selection.
6. **Hunk (`panel.rs` lines 1513, 1517).** Adds `// design: allow[test/literal-size]` markers above `assert_eq!(after.r, 0.12345679_f32, ...)` and `assert!((0.45..=0.55).contains(&host.get().r), ...)`, leaving the upstream test expressions unchanged.
7. **If reverted.** `craft-design-lint::workspace mapped_crates_have_no_findings` fails on `test/literal-size` because `by_role` in the same function brings it into `SHOWS`.
8. **How checked.** `cargo test -p craft-design-lint --all-targets`: 28 passed, 0 failed; full workspace suite: 22,340 passed, 0 failed.

9. **Role.** `crates/design-lint/src/workspace.rs` lists fixed-field public types exempt from `#[non_exhaustive]` (`CLOSED`).
10. **Hunk (`workspace.rs` line 88).** Adds `"UnderlineFrame"` (`crates/ui-widgets/src/tabs/underline.rs`, introduced by upstream PR #4678 and constructed via struct literals in `tab_underline.rs`).
11. **If reverted.** `craft-design-lint::workspace mapped_crates_have_no_findings` fails with `error[api/non-exhaustive]` on `UnderlineFrame`.
12. **How checked.** `cargo test -p craft-design-lint --all-targets`: 28 passed, 0 failed.

13. **Role.** `crates/media-catalog/src/files.rs` (`#[cfg(windows)] decode_path`) decodes little-endian UTF-16 byte blobs stored in the catalog database into Windows `PathBuf`s.
14. **Hunk (`files.rs` lines 45–50).** Replaces `bytes.chunks_exact(2)` + `.remainder()` with `bytes.as_chunks::<2>()` + `chunks.iter().map(|&p| u16::from_le_bytes(p))`.
15. **If reverted.** `cargo clippy --workspace --all-targets -- -D warnings` fails on Rust 1.99 with `clippy::chunks-exact-to-as-chunks`.
16. **How checked.** `cargo clippy --workspace --all-targets -- -D warnings`: exit 0; `cargo nextest run --workspace --all-features`: 22,340 passed, 0 failed.

## Upstream code that forced this answer

1. `crates/ui-widgets/src/tabs/underline.rs:7`:
```rust
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct UnderlineFrame {
    pub rect: Rect,
    pub moving: bool,
}
```
Constructed via struct literal (`UnderlineFrame { rect: Rect::NOTHING, moving: false }`) in `crates/ui-widgets/tests/it/tab_underline.rs:12`. Listing `"UnderlineFrame"` in `CLOSED` preserves upstream's public struct and test call sites without adding breaking changes.

2. `crates/color-ui/src/ui/panel.rs:1513,1517` (from upstream `f9d5bcc614`): checks normalized float RGB channel values `0.12345679_f32` and `0.45..=0.55` in a trial calling `fixture.by_role(...)`. Annotating those two assertions leaves upstream's assertions bit-identical.

3. `crates/ui-contract/src/runtime/keys/input.rs:539,762`:
```rust
fn ends_pass(&self, ctx: &Context, viewport: ViewportId, batch: &Batch, event: &KeyEvent) -> bool {
...
let (batch, visible, later, split) = with(ctx, viewport, |stage| {
```
Merged alongside the fork's `space_releases` / `space_release_pending` handling.

## Measured

| suite | result |
|---|---|
| `cargo nextest run` (14 fork crates + `craft-pages --features screen-testing --lib`) | **4,632 + 129 = 4,761 passed, 0 failed, 0 skipped** (`468.27s`) |
| `cargo nextest run --workspace --all-features --no-fail-fast --test-threads 4` | **22,340 passed (7 slow), 0 failed, 62 skipped** (`2,124.57s`) |
| `cargo clippy --workspace --all-targets -- -D warnings` | **exit 0** (`17.2s` warm / `206.11s` initial) |
| `cargo test -p craft-design-lint --all-targets` | **28 passed (1 slow), 0 failed, 0 skipped** (`104.04s`) |
| `rustfmt --edition 2024 --check` (repaired files) | **exit 0** |
