# craft-libs v1.2.2

craft-libs v1.2.2 merges upstream `main` (`dbcdfc8354..e579081870`) at `HEAD` `e35a156926` (`4 files changed, 138 insertions(+), 10 deletions(-)`), preserves every fork capability across 0 dual-modified files, and resolves every post-merge gate and test delta.

## What's Changed

- **Upstream sync (`4787447762`).** Merged `dbcdfc8354..e579081870` (9 commits, 7 non-merge; 4 files changed, 138 insertions(+), 10 deletions(-)), keeping wrapped check-box row labels whole across resizes (`photocraft#18833`) and measuring sized dialog overlays in their placement rect (`photocraft#18850`).
- **Post-merge fixes / docs:** `e35a156926 fix(ui-panels): satisfy design-lint in dialog sized trial`.

## The changes, verbatim

```diff
diff --git a/crates/ui-panels/src/dialog/trials.rs b/crates/ui-panels/src/dialog/trials.rs
index cb49448810..7c18ff9936 100644
--- a/crates/ui-panels/src/dialog/trials.rs
+++ b/crates/ui-panels/src/dialog/trials.rs
@@ -1194,6 +1194,9 @@ fn an_armed_answer_waits_until_its_prompt_was_seen() {
     assert_eq!(closed.get(), Some(CloseReason::Activated), "after the delay the answer takes the click");
 }
 
+/// Default overlay size of the resizable dialog whose side buttons should stay in a column.
+const SIZED_DIALOG_ROOM: Vec2 = Vec2::new(700.0, 400.0);
+
 /// photocraft#18850: a resizable dialog with a default size, shown by an app whose panels already took the window's
 /// height (its flow has no room left), stands its side buttons in one column in a window tall enough for them. Its
 /// measuring run took the room from that flow, 0 high, and stood the buttons in a row.
@@ -1203,13 +1206,14 @@ fn a_sized_dialog_shown_after_the_apps_panels_keeps_its_side_buttons_in_a_column
     let shown = std::rc::Rc::clone(&open);
     let mut fixture = Fixture::new(move |ui| {
         // The app's panels take the whole height first.
+        // design: allow[contract/allocate](the trial fills the flow before opening the dialog to reproduce photocraft#18850)
         ui.allocate_space(Vec2::new(ui.available_width(), ui.available_height()));
         let mut now = shown.get();
         if now {
             Dialog::new("Options")
                 .opened(Bind::bound(&mut now))
                 .resizable(true)
-                .overlay(|overlay| overlay.size(Vec2::new(700.0, 400.0)))
+                .overlay(|overlay| overlay.size(SIZED_DIALOG_ROOM))
                 .button_place(ButtonPlace::Side)
                 .buttons([
                     FooterButton::new("OK", DialogRole::Accept),

diff --git a/design/exceptions/craft-ui-panels/dialog.toml b/design/exceptions/craft-ui-panels/dialog.toml
index 88f56e78b1..d20e861041 100644
--- a/design/exceptions/craft-ui-panels/dialog.toml
+++ b/design/exceptions/craft-ui-panels/dialog.toml
@@ -1 +1,9 @@
 config_version = 1
+
+[[exception]]
+name = "sized-dialog-trial-panels-room"
+kind = "marker"
+rule = "contract/allocate"
+path = "crates/ui-panels/src/dialog/trials.rs"
+reason = "The trial fills the flow with the app's panels before opening the dialog to reproduce photocraft#18850."
+count = 1
```

## Each hunk, in order

1. `crates/ui-panels/src/dialog/trials.rs`:
   - **Role.** Owns layout/behavior trials for `craft-ui-panels` modal and resizable dialogs, including side-button column placement (`photocraft#18850`).
   - **Hunk.** Extracts `const SIZED_DIALOG_ROOM: Vec2 = Vec2::new(700.0, 400.0);` above `a_sized_dialog_shown_after_the_apps_panels_keeps_its_side_buttons_in_a_column`, replaces the inline `Vec2::new(700.0, 400.0)` inside `.overlay(|overlay| overlay.size(SIZED_DIALOG_ROOM))`, and adds `// design: allow[contract/allocate](the trial fills the flow before opening the dialog to reproduce photocraft#18850)` above `ui.allocate_space(...)`.
   - **If reverted.** `craft-design-lint --all-targets` fails on inline numeric size literal and unannotated `contract/allocate` call inside `a_sized_dialog_shown_after_the_apps_panels_keeps_its_side_buttons_in_a_column`.
   - **How checked.** Ran `craft-design-lint --all-targets` (`28 passed`, `85.64s`), `craftlibs_fork_tests` (`4635 passed` + `129 passed`, `562.4s`), `craftlibs_clippy` (exit 0, `73.97s`), and `craftlibs_workspace_tests` (`22355 passed (5 slow), 62 skipped`, `1928.12s`) on `e35a156926`.
2. `design/exceptions/craft-ui-panels/dialog.toml`:
   - **Role.** Owns the `craft-design-lint` exception registry for `craft-ui-panels` dialog sources and trials.
   - **Hunk.** Adds `[[exception]]` entry `sized-dialog-trial-panels-room` (`kind = "marker"`, `rule = "contract/allocate"`, `path = "crates/ui-panels/src/dialog/trials.rs"`, `count = 1`).
   - **If reverted.** `craft-design-lint --all-targets` rejects the `design: allow[contract/allocate]` marker in `crates/ui-panels/src/dialog/trials.rs` as an unregistered marker exception.
   - **How checked.** Ran `craft-design-lint --all-targets` (`28 passed`, `85.64s`) and full workspace verification on `e35a156926`.

## Upstream code that forced this answer

- `crates/ui-panels/src/dialog/trials.rs:1200-1213`
```rust
#[trial]
fn a_sized_dialog_shown_after_the_apps_panels_keeps_its_side_buttons_in_a_column() {
    let open = std::rc::Rc::new(Cell::new(true));
    let shown = std::rc::Rc::clone(&open);
    let mut fixture = Fixture::new(move |ui| {
        // The app's panels take the whole height first.
        ui.allocate_space(Vec2::new(ui.available_width(), ui.available_height()));
        let mut now = shown.get();
        if now {
            Dialog::new("Options")
                .opened(Bind::bound(&mut now))
                .resizable(true)
                .overlay(|overlay| overlay.size(Vec2::new(700.0, 400.0)))
```

## Measured

| suite / gate | commit | result |
|---|---|---|
| `craftlibs_clippy` | `e35a156926` | exit 0 (73.97s) |
| `craftlibs_design_lint` | `e35a156926` | 28 passed, exit 0 (85.64s) |
| `craftlibs_fork_tests` | `e35a156926` | 4635 + 129 passed, exit 0 (562.4s) |
| `craftlibs_workspace_tests` | `e35a156926` | 22355 passed (5 slow), 62 skipped, exit 0 (1928.12s) |
