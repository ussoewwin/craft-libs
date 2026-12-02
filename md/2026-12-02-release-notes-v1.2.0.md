# craft-libs v1.2.0

craft-libs v1.2.0 changes how a lost pointer button is detected. The window layer now releases a button only when the OS reported that button down; input delivered by an application keeps its button held between passes, so a drag reaches every pointer move. The undecorated-window resize release keeps its earlier behaviour.

## What's Changed

- **A press stays down while the pointer moves.** `Record::os_reported` holds the buttons the OS reported down since the last button event. The lost-button filter checks that record before synthesising a release, so a press injected into the input is not cancelled behind the application's back.
- **The OS report is tracked per pass.** `os_reported` accumulates while a pass carries no button event and is replaced by the OS's current set when a button event arrives, so a new press sequence starts from the OS's own state.
- **The resize release was restored.** An earlier change also gated the undecorated-window resize release; `runtime::windows::a_press_is_released_after_an_os_resize_of_an_undecorated_window` failed, so that gate was removed and the trial passed again.
- **Commit range:** `8063582ffe Changelog: v1.2.0
8a6e380dff Restore OS-resize press release for undecorated windows
054b01a31f Gate window-driven releases on the OS button report
3e3cfa39cd Fix drags ended by a button the OS never reported down`
- **Range size:** 2 files changed, 23 insertions(+), 2 deletions(-)

## The change, verbatim

```
diff --git a/crates/ui-contract/src/runtime/windows.rs b/crates/ui-contract/src/runtime/windows.rs
index e1ac098590..33ae700332 100644
--- a/crates/ui-contract/src/runtime/windows.rs
+++ b/crates/ui-contract/src/runtime/windows.rs
@@ -142,6 +142,9 @@ pub(crate) struct Record {
     hidden: bool,
     /// The buttons that are down as the viewport's events left the input hook.
     buttons_down: Vec<egui::PointerButton>,
+    /// The buttons the OS reported down since the last button event of the input: only a button it reported can be
+    /// lost between passes, so a press that came from injected or test input is never released behind the app's back.
+    os_reported: HeldButtons,
     /// Whether the user can resize the window; unknown for a window not opened by `show_viewport`.
     resizable: Option<bool>,
     /// Whether the window was opened hidden and its first pass has not run yet.
@@ -361,6 +364,7 @@ pub(crate) fn input_hook(ctx: &Context, input: &mut RawInput) -> bool {
         input.events.iter().any(|event| matches!(event, egui::Event::PointerButton { button: egui::PointerButton::Primary, pressed: false, .. }));
     let no_button_event = !input.events.iter().any(|event| matches!(event, egui::Event::PointerButton { .. }));
     let (buttons, command, tracked) = shared(ctx, |shared| (shared.system_buttons, shared.system_command, shared.tracked_move));
+    let os_held = buttons.unwrap_or(HeldButtons::NONE);
     let primary_held = buttons.is_some_and(|held| held.contains(HeldButtons::PRIMARY));
     if tracked.is_some()
         && let Some(command) = command
@@ -371,8 +375,12 @@ pub(crate) fn input_hook(ctx: &Context, input: &mut RawInput) -> bool {
     }
     let lost: Vec<egui::PointerButton> = match buttons {
         Some(held) if no_button_event => {
-            let down = PerViewport::<Record>::with(ctx, viewport, |record| record.buttons_down.clone());
-            down.into_iter().filter(|button| !held.contains(held_of(*button)) && !injected::held_button(ctx, viewport, *button)).collect()
+            let (down, reported) = PerViewport::<Record>::with(ctx, viewport, |record| (record.buttons_down.clone(), record.os_reported));
+            down.into_iter()
+                .filter(|button| {
+                    reported.contains(held_of(*button)) && !held.contains(held_of(*button)) && !injected::held_button(ctx, viewport, *button)
+                })
+                .collect()
         }
         _ => Vec::new(),
     };
@@ -406,6 +414,11 @@ pub(crate) fn input_hook(ctx: &Context, input: &mut RawInput) -> bool {
         if release {
             raw_input::push_release(input, primary, record.last_pos.unwrap_or(Pos2::ZERO));
         }
+        if no_button_event {
+            record.os_reported.insert(os_held);
+        } else {
+            record.os_reported = os_held;
+        }
         raw_input::follow_buttons(&input.events, &mut record.buttons_down, &mut record.last_pos);
         (release || !lost.is_empty(), handed_off)
     });
```

## Each hunk, in order

1. **Role.** `crates/ui-contract/src/runtime/windows.rs` converts the window system's button state into the input events of each pass, including the recovery of a button the OS stopped reporting.
2. **Hunk 1 - the record.** `os_reported: HeldButtons` is added to `Record`, which is per viewport and lives for the pass sequence. Nothing else reads it until the recovery path.
3. **Hunk 2 - the filter.** `down.into_iter().filter(|button| reported.contains(held_of(*button)) && !held.contains(held_of(*button)) && !injected::held_button(...))`: a button the OS never reported is no longer synthesised as released. The two existing guards (the OS set and the injected-button set) are kept.
4. **Hunk 3 - the update.** `if no_button_event { record.os_reported.insert(os_held); } else { record.os_reported = os_held; }`: an event-free pass extends the record; a pass with a button event restarts it from the OS report.
5. **If this were reverted.** The first pointer move after a press arrives with a synthesised release, the canvas drag commits early and `layout_perf::move_drag_follows_the_pointer_and_is_one_undo_step` fails with the layer bounds translated before the real release.
6. **How it is checked.** `cargo nextest run -p craft-font-manager -p craft-font-store -p craft-audio -p craft-print -p craft-ui-contract -p craft-ui-panels -p craft-ui-widgets -p craft-pages -p craft-zip -p craft-video -p craft-webp -p craft-psd --no-fail-fast --test-threads 4`: 3,902 passed, 0 failed. `cargo nextest run --profile ci --workspace`: 21,789 passed, 0 failed, 67 skipped. `runtime::windows::a_press_is_released_after_an_os_resize_of_an_undecorated_window`: 1 passed.

## Upstream code that forced this answer

`crates/window/src/system.rs`, the new Windows button source (line numbers from HEAD):

```
36: 
37: /// The buttons down from the state of the physical left, right, middle and two extra buttons, in that order. With
38: /// `swapped`, the right button is the primary one and the left button the secondary one.
39: #[cfg_attr(not(windows), allow(dead_code))]
40: fn physical_buttons(physical: [bool; 5], swapped: bool) -> HeldButtons {
41:     let [left, right, middle, extra1, extra2] = physical;
42:     let (primary, secondary) = if swapped { (right, left) } else { (left, right) };
43:     let mut held = HeldButtons::NONE;
44:     for (down, button) in [
45:         (primary, HeldButtons::PRIMARY),
46:         (secondary, HeldButtons::SECONDARY),
```

`crates/ui-contract/src/runtime/windows.rs`, the recovery path (line numbers from HEAD):

```
360:     let undecorated = base.caps.contains(Caps::OS_RESIZES_UNDECORATED) && window_info(ctx, viewport, &base).chrome == WindowChrome::Integrated;
361:     let size = viewports::inner_size_in(input, viewport);
362:     let pass = pass::pass_nr(ctx, viewport);
363:     let os_released =
364:         input.events.iter().any(|event| matches!(event, egui::Event::PointerButton { button: egui::PointerButton::Primary, pressed: false, .. }));
365:     let no_button_event = !input.events.iter().any(|event| matches!(event, egui::Event::PointerButton { .. }));
366:     let (buttons, command, tracked) = shared(ctx, |shared| (shared.system_buttons, shared.system_command, shared.tracked_move));
367:     let os_held = buttons.unwrap_or(HeldButtons::NONE);
368:     let primary_held = buttons.is_some_and(|held| held.contains(HeldButtons::PRIMARY));
369:     if tracked.is_some()
370:         && let Some(command) = command
371:     {
372:         let mac = base.os == Os::Mac;
373:         let modifiers = egui::Modifiers { command, mac_cmd: command && mac, ctrl: command && !mac, ..egui::Modifiers::NONE };
374:         input.events.push(egui::Event::ModifiersChanged(modifiers));
375:     }
376:     let lost: Vec<egui::PointerButton> = match buttons {
377:         Some(held) if no_button_event => {
378:             let (down, reported) = PerViewport::<Record>::with(ctx, viewport, |record| (record.buttons_down.clone(), record.os_reported));
379:             down.into_iter()
380:                 .filter(|button| {
381:                     reported.contains(held_of(*button)) && !held.contains(held_of(*button)) && !injected::held_button(ctx, viewport, *button)
382:                 })
383:                 .collect()
384:         }
385:         _ => Vec::new(),
386:     };
387:     let (released, handed_off) = PerViewport::<Record>::with(ctx, viewport, |record| {
388:         let resized =
389:             record.resizable != Some(false) && matches!((record.last_inner_size, size), (Some(before), Some(now)) if size_changed(before, now));
390:         record.last_inner_size = size.or(record.last_inner_size);
391:         let handed_off = record.handoff.is_some_and(|handoff| handoff.released.is_none() && handoff.pass < pass) && !primary_held;
392:         if handed_off {
393:             record.handoff = record.handoff.map(|handoff| HandOff { released: Some(pass), ..handoff });
394:         }
395:         let primary = egui::PointerButton::Primary;
396:         // A lost primary release already ends the press.
397:         let release =
398:             record.buttons_down.contains(&primary) && !lost.contains(&primary) && ((undecorated && resized) || (handed_off && !os_released));
399:         if !lost.is_empty() {
400:             let at = input
401:                 .events
402:                 .iter()
403:                 .rev()
404:                 .find_map(|event| match event {
405:                     egui::Event::PointerMoved(pos) => Some(*pos),
406:                     _ => None,
407:                 })
408:                 .or(record.last_pos)
409:                 .unwrap_or(Pos2::ZERO);
410:             for button in &lost {
411:                 raw_input::push_release(input, *button, at);
412:             }
413:         }
414:         if release {
415:             raw_input::push_release(input, primary, record.last_pos.unwrap_or(Pos2::ZERO));
416:         }
417:         if no_button_event {
418:             record.os_reported.insert(os_held);
419:         } else {
420:             record.os_reported = os_held;
421:         }
422:         raw_input::follow_buttons(&input.events, &mut record.buttons_down, &mut record.last_pos);
423:         (release || !lost.is_empty(), handed_off)
424:     });
425:     if handed_off && tracked == Some(viewport) {
```

On a machine with no physical button down, `buttons_held()` answers an empty set. The recovery at lines 372-378 read that as "the button went up" and pushed a release into the pass, even when the press had arrived through the application's own input. That is the line the fix gates.

## What Was Checked

- Full workspace at HEAD: 21,789 passed, 0 failed, 67 skipped (483.423 s).
- The fork's twelve crates: 3,902 passed, 0 failed (192.343 s).
- `runtime::windows::a_press_is_released_after_an_os_resize_of_an_undecorated_window`: 1 passed, 0 failed.
- `APPDATA` and `LOCALAPPDATA` were set in every cargo shell. Without them `craft-ipc::resolve_points_at_a_private_craft_dir` and `craft-nightly::prepare_launch_installs_process_wide_nightly_profile` fail for environmental reasons; with them the full workspace is green.

## What these numbers do not prove

The trials run on Windows with a synthetic pointer; they do not exercise a physical mouse whose OS button report lags the event. A GPU process aborted at exit can leave a later binary's trials unrun under parallel load; the fork's twelve crates and this workspace contain no GPU binaries.

## Re-derive

`git diff v1.1.9..HEAD -- crates/ui-contract/src/runtime/windows.rs`; `git log --oneline v1.1.9..HEAD`; `git diff --shortstat v1.1.9..HEAD`; the two commands under "How it is checked".
