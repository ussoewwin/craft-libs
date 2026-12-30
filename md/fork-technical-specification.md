# Craft-Libs Fork Technical Specification & Upstream Delta Guide

> **Repository:** `ussoewwin/craft-libs` (Branch: `main`)  
> **Upstream Tracking:** `storytold/craft-libs` (Branch: `main`)  
> **Target Consumer:** PhotoCraft & Native Craft Applications  
> **Author:** ussoewwin  
> **Standard:** Strict Rust (Clean Room, `unsafe_code = "deny"`, Zero Panics / Zero Unwraps in Non-Test Code)  

---

## 1. Overview & Architectural Scope

This specification provides comprehensive technical documentation for the `ussoewwin/craft-libs` fork. `craft-libs` is the shared Rust foundation powering the Craft application suite (including PhotoCraft, ArtCraft, DesignCraft, and VectorCraft).

The fork maintains strict synchronization with official upstream (`storytold/craft-libs:main`) while introducing critical architectural fixes, host stability improvements, format decoder enhancements, and Photoshop 1:1 behavioral parity.

### Active Core Fork Enhancements
1. **Host Accessibility Crash Prevention (`craft-ui-contract`)**: Eliminates unwrap panics in Windows UI Automation (UIA) adapters triggered by transient dangling relation references in popup/menu transitions (`drop_dangling_relations`). Upstreamed via PR #2328.
2. **Canvas Space-Key Hand Tool Preservation (`craft-ui-contract`, `craft-ui-panels`, `craft-ui-widgets`, `craft-pages`, `craft-color-ui`, `craft-draw`)**: Resolves keyboard event hijacking where pressing `Space` inadvertently activated previously focused widgets instead of delegating to the canvas Hand/Pan tool. Preserves explicit opt-in for `Button` and `FlyoutButton` via `with_space_activation()`.
3. **Resilient Peripheral Retention (`craft-print`)**: Prevents erasure of remembered printer configurations caused by transient spooler polling delays.
4. **Comprehensive East Asian Typographical Classification & Consolidated Localization (`craft-font-manager`)**: Introduces full CJK font classification heuristics (Mincho, Gothic, Maru Gothic, Kaisho, Pop), localized family-name records (`localized_families` fallback; the fork's Japanese/Korean force-localized override was retired in `f59cd08e953a`), canonical Kana sample previews (`あいうえお`), and consolidated font localization with `localized_families` fallback.
5. **Merged PSD Layer Transparency & Layr Block Handling (`craft-psd`)**: Accurately recognizes merged transparency from global `Layr` blocks with negative layer counts and ensures zero-count layers fall through to inspect `Mt16` / `Mt32` tagged blocks.
6. **Large ZIP Archive EOCD64 Scanner & Zip-Bomb Protection (`craft-zip`)**: Implements chunked scanning with overlap carry in `scan_offsets`, ensuring archives with stubs/prefixes larger than 64KiB correctly identify ZIP64 end-of-central-directory records and enforce entry limits.

### Architectural Harmonization & Upstream Convergence (`v1.0.3` -> `v1.4.2`)
- **Title Bar & Menu Bar Layout Alignment (`craft-ui-shell`, `craft-menu`, `craft-ui-widgets`)**: Upstream modernized the title bar layout pipeline via `TitleBar::show_titled`. Custom width negotiation hooks (`leading_width`, `own_width`, `inline_width`) were retired in v1.0.2 to restore clean upstream code alignment while ensuring all 10 menu items display side-by-side without overflow.
- **Tool Rail Localization Architecture (`craft-ui-panels`)**: Tool command translation was transitioned directly to the official `CommandState::title` system in `framework.rs`, allowing retirement of custom `RailLabels` hooks while strictly preserving `FlyoutButton`'s `with_space_activation()` keyboard policy.
- **Windows Lost-Button Touch Handling (`craft-ui-contract`, `v1.2.3`)**: Fork's temporary `Record::os_reported` filter in `crates/ui-contract/src/runtime/windows.rs` was retired in `8f00aad601` after upstream introduced `follow_touch` / `touching` and `injected::held_button` (the 1-line omitted upstream doc comment above `synthesized_releases` was restored in `v1.4.0` merge `416eaa1bcd`, returning `runtime/windows.rs` to `0` diff vs `b4436502e0`).
- **Vorbis Decoding, Crop Filter Bar & Dynamic PDF Resolution (`v1.2.4`)**: Native `CodecId::Vorbis` decoding landed in `crates/audio/src/track.rs` (`8ef6511224`, keeping fork E-AC-3/ALAC unit checks while testing `CodecId::H264` as unsupported); `LayersPanel::filter_enabled(false)` (`storytold/craft-libs#6103`) enabled PhotoCraft `#21144` to retire its `#17660` outer filter bar; `winprint 148d4a68` (`32fb22de8c`) moved `windows.data.pdf.dll` to runtime lookup; and `crates/atomic/src/tests.rs` (`086f04bd7f`) inspects locked Windows destinations via `std::fs::metadata(&p).ok().map(|m| m.len())`.
- **Input Hook `keyed` Integration & PhotoCraft Consumer Boundary (`v1.2.5` -> `v1.2.9`)**: `v1.2.5` (`28c66e8463` / `ae4b72bd6f` / `b850473458`) unified `WordRun::KEYS` (`with_moves().with_space_activation()`), updated `egui_fork::REV`, and aligned `ZoomFloor` / `ZoomDrag::START` / `EDGE_REVEAL_STRIP` / `cmd_move_cursor`; `v1.2.9` (`4647d76758`) preserved fork `space_releases` / `space_release_pending` beside upstream's `(keyed, visible)` tuple in `crates/ui-contract/src/runtime/keys/input.rs` and kept `surface::root_widget` beside upstream's surface-limit trials in `crates/ui-contract/src/testing/surface.rs`. On the consumer boundary, `crates/ui-shell` (`StartAction::OpenRecent` / `RecentFile`) stays `0` diff against `upstream/main`: PhotoCraft's automatic pruning of missing recent files on `NotFound` (`prune_missing_recent`, PhotoCraft `8eff91c6b9`) is owned entirely in PhotoCraft's `crates/ui-egui` without altering `craft-ui-shell` types or actions.
- **UI-Contract Input Alignment & PhotoCraft MCP Consumer Boundary (`v1.3.0` -> `v1.3.1`)**: `v1.3.0` (`3cbe523bb3`) updated `egui_fork::REV = dab3e05b3ee4636814834c5d846e12ebcf133dc6` while keeping `winit = 60d49bec0ab21a0f085dd0f89587771d42fdeda4`, and `v1.3.1` (`b69e9ab275` / `7f0b3306fb`) merged `raster3d` `view_normal` 9-term interpolation, preserved `Strip::last_press_of` / `LastPressCounts` / `space_release_pending` beside upstream `digit_only` in `crates/ui-contract/src/runtime/keys/input.rs`, and cleaned up five `.map_err(at)` borrows in `crates/aaf/src/aaf/turnover.rs`. On the consumer boundary, `crates/automation` and `crates/control` stay at `0` diff for PhotoCraft's MCP/automation enhancements (`9a7b90cf10`: `command_list` opacity/blend keywords, `layer.new.layer` `position: "aboveClipGroup"`, and `select.magicWand` / `paint.bucket` `closeGaps`), which live entirely in `photocraft` (`crates/algo`, `crates/engine-core`, `crates/engine-paint`, `crates/automation`). The selection-result observability addition (`6cf5bfe25c`, 2026-12-16: `selectionBounds` / `selectionArea` / `deltaArea` in selection command results and `selectionArea` in `document.inspect`) lives entirely in `photocraft` (`crates/engine-core`), keeping `crates/automation` and `crates/control` at `0` diff.
- **Egui Pin Update, Draw Bounds, Shared Modifiers & Windows Reserved-Shortcut Alignment (`v1.3.2` -> `v1.3.3`)**: `v1.3.2` (`a3dafe3d1d`) updated the `md/` consumer-boundary documentation on top of `v1.3.1`, and `v1.3.3` (`6ff21e50c1` / `b095a51cf3` / `92411bc39d`) merged `afab6167eb..ba31c631cc` (`489` commits, `0` conflicts, `15` dual-modified files), updating `egui_fork::REV` to `2bb73d8a200c75634e547460124e6ed1b280547f` (with `winit` at `60d49bec0ab21a0f085dd0f89587771d42fdeda4`), widening `LINE_WEIGHT_RANGE` (`0.0..=1000.0`) / splitting `Arrowheads::ARROW_WIDTH` and `ARROW_LENGTH` in `crates/draw`, unifying `Mods::to_egui` platform modifier folding across `crates/keymap/src/egui.rs` and `crates/ui-contract/src/runtime/egui/injected.rs`, and updating `reopened_selectable_text_leaves_modified_escape_available` in `crates/ui-widgets/tests/it/text/selectable.rs` to bind and send `Cmd+Alt+Shift+Escape` (avoiding Windows OS-reserved `Cmd+Escape` while remaining non-plain under `TypingRule::PlainKeysWait`). All four verification suites pass on `b095a51cf3` (`103` design-lint, `6,884 + 162` fork, `clippy` exit 0, `30,249` workspace tests).
- **Korean Font-Name Rule Then Upstream `shown_name` (`v1.3.4`)**: `v1.3.4` (`ae4ec10628` / `b59b6ad4b4` / `d9671b1eb8` / `071b52331b` / `52a2f16e84`) merged upstream `e4c775e77d..c761a3a993` (`43 files changed, 3,239 insertions(+), 336 deletions(-)`, `0` conflicts): `b59b6ad4b4` strips the Windows verbatim prefix in `resolve_existing_prefix` (`crates/nightly/src/validate.rs`), `d9671b1eb8` extended the fork's Korean localized-name rule, and `071b52331b` ports upstream `639396c9`'s gradient overlay `parts.rs` add-band change. The post-release `f59cd08e953a` (2026-12-18) retired the fork's font-name override (`shown_localized`) for upstream `shown_name`, so font names follow the English-font-names preference in every interface language (upstream photocraft `#10321`). All four verification suites pass on `f59cd08e953a` (`103` design-lint, `7,257 + 172` fork, `clippy` exit 0, `31,474` workspace tests).
- **Upstream Sync `v1.3.6` (fork `RowText`, stack bound, Windows trials)**: `4ee84199ce` merges upstream `299d1c0bc2..9445575783` (`314 files changed, 25,354 insertions(+), 1,182 deletions(-)`, 3 conflicts, `14` dual-modified kept files): `8669a5ffd9` re-applies `RowText { text, auto }` / `sample_choice_auto` beside upstream's `unavailable` / `open` / `.chosen(item.row.selected)` and keeps the fork's 640 KiB nesting stack bound over upstream's `show_sixteen_deep_on`, while `87000f695d` adapts the Windows trials to the fork's `LocalStorageFiles::key` `/` separators and `craft_mcp::roots::display_path` roots (upstream `5af9ea2b61` had changed them to the raw platform forms); `clipboard_tests.rs` takes upstream's OS-aware expectation. `egui_fork::REV = 600b52a40c0198f45567e3768eb359182aae7675`, `winit = 60d49bec0ab21a0f085dd0f89587771d42fdeda4`. All four verification suites pass on `87000f695df2` (`113` design-lint, `7,753 + 174` fork, `clippy` exit 0, `32,939` workspace tests). The PhotoCraft fork marker `brush_picker_content_size` (2026-12-20) records the brush-preset chip popup content fit beside these craft-libs markers (26 markers in the guard).
- **Upstream Sync `v1.3.7` (`has_saved_placement_size` / `start_size`)**: `08ccd985da` merges upstream `51f9512fe1..fc55f798b2` (`418` commits / `297` non-merge; `367 files changed, +27,661 / -1,595`, `0` conflicts, `6` dual-modified kept files; `dropped_upstream = 0`, `lost_fork = 0`). Post-merge addition `2488e26438` (`2488e26438c9433940fc52546c9b0c4827d2ec7f`) adds `has_saved_placement_size` (`crates/ui-contract/src/contract/body/placement.rs:67`, re-exported via `crates/ui-contract/src/contract/body.rs:32` and `crates/ui-contract/src/contract/mod.rs:68`), `PresetPicker::start_size` (`crates/ui-patterns/src/patterns/presets/picker.rs:357,431,499,568,663`), and `BrushPresetPicker::start_size` (`crates/draw/src/ui/brush_presets/picker.rs:504,555,587,770-771`) so initial unsaved popovers open start-aligned (`Align::Start`) with resize headroom while reopens after user resize centre on the field (`Align::Center`). `egui_fork::REV = 600b52a40c0198f45567e3768eb359182aae7675`, `winit = 60d49bec0ab21a0f085dd0f89587771d42fdeda4`. All four verification suites pass on `2488e26438` (`114` design-lint, `7,936 + 178` fork, `clippy` exit 0, `33,373` workspace tests; `61.08s / 910.77s / 168.59s / 3013.12s`).
- **Upstream Sync `v1.3.8` (`ui-contract` Windows stack-frame boxing & consumer boundary)**: `f8d37e8ebe` merges upstream `55a005a043..c3fb99ac7c` (`911` commits / `686` non-merge; `962 files changed, +76,749 / -7,309`, `3` conflicts resolved in `crates/ui-contract/tests/it/runtime/nesting.rs`, `crates/ui-panels/src/rails/flyout.rs`, and `crates/ui-panels/tests/it/panels/footer.rs`; `dropped_upstream = 0`, `lost_fork = 0`). Post-merge repair `620122c825` (`620122c825caf491407910088f36788f3bcafadf`) boxes recursive frame state (`Cx`, `Pass`, `MemoryStage`, `BodyRun`, `BodyCx`, `Installed`) in `crates/ui-contract/src/{runtime/env.rs,contract/run.rs,contract/run/typed.rs,contract/body/hooks.rs,layout/body.rs}` off the stack to fit the 448 KiB Windows limit. `egui_fork::REV = 3825167ffcd80f99c1c72993f084d7cd86c50ba9`, `winit = 60d49bec0ab21a0f085dd0f89587771d42fdeda4`. All four verification suites pass on `620122c825` (`115` design-lint, `8,388 + 179` fork, `clippy` exit 0, `34,384` workspace tests; `134.70s / 1,854.05s / 401.98s / 6,219.74s`; job `20261223-203806-craftlibs_all-79557a`). On the consumer boundary, PhotoCraft `v1.7.4` `workspace_full_reset` (`05845a4149`, upstream `#29811`) stays `0` diff in `craft-libs`.
- **Upstream Sync `v1.4.2` (`primitives::color_ranges`, `LiftWindow::egui_layer`, `rustc 1.101.0`, `d07d6f8530`)**: `6c2f8be28e` merges upstream `3355070129..baecf376e7` (`1,750` commits / `934` non-merge; `1,616` files changed, `+197,515 / -16,163`, `4` conflicts resolved: `crates/font-manager/src/picker/rank.rs`, `crates/ui-contract/src/primitives/mod.rs`, `crates/ui-contract/src/runtime/keys/input.rs`, `crates/ui-contract/src/runtime/windows/lift.rs`; `dropped_upstream = 0`, `lost_fork = 0`). Post-merge commits `463c69b8bf` / `eaf0266016` adopt upstream `primitives::color_ranges` (`4f779c88fe`, dropping duplicate fork `runtime::egui::text_ink`), `e31ad31246` threads `egui_layer: Option<areas::Layer>` through `LiftWindow`, and `d07d6f8530` replaces `% 2 == 0` with `is_multiple_of(2)` in `crates/mesh-ops/src/outline.rs`. Local `stable` was updated from `1.99.1` to `1.101.0` (`4fe83d837`) to match upstream CI (`019b8098b9` `craft-font-store` test unmodified). `egui_fork::REV` remains `3825167ffcd80f99c1c72993f084d7cd86c50ba9` and `winit` updates to `b760984a9ed185e0ad3458b5f958f03a05a4cc61`. All four verification suites pass on `d07d6f8530` (`217` design-lint, `10,278 + 191` fork, `clippy` exit 0, `40,506` workspace tests; `133.67s / 1,099.31s / 679.32s / 5,978.01s`). PhotoCraft `v1.7.8` (`506ed515e5`) pins `d07d6f8530` across `48+1` manifest refs (`125` `Cargo.lock` entries, `zbus = 5.19.1`).
- **Upstream Sync `v1.4.1` (`space_release` `IdMap<(Id, bool)>`, `12413c88fc`)**: `d0684ff8ab` merges upstream `b4436502e0..3355070129` (`2,281` commits / `1,262` non-merge; `1,313` files changed, `+148,274 / -9,978`, `7` conflicts resolved: `rows.rs`, `body/hooks.rs`, `body/size.rs`, `run.rs`, `run/typed.rs`, `runtime/keys/input.rs`, `runtime/keys/route.rs`; `dropped_upstream = 0`, `lost_fork = 0`). Post-merge repair `12413c88fc` updates `space_release` in `crates/ui-contract/src/runtime/keys/route.rs` from `IdMap<Id>` to `IdMap<(Id, bool)>` to match upstream repeat tracking. `egui_fork::REV` remains `3825167ffcd80f99c1c72993f084d7cd86c50ba9` and `winit` remains `60d49bec0ab21a0f085dd0f89587771d42fdeda4`. All four verification suites pass on `12413c88fc` (`177` design-lint, `9,676 + 182` fork, `clippy` exit 0, `38,344` workspace tests; `61.89s / 1,498.01s / 617.34s / 6,384.40s`). PhotoCraft `v1.7.7` (`0fd398f87f`) pins `12413c88fc` across `48+2` manifest refs (`121` `Cargo.lock` entries).
- **Upstream Sync `v1.4.0` (`0`-diff `runtime/windows.rs` & `ui-test-kit/src/windows.rs`, stack boxing, `content_in_bar`, unhosted `screen-testing` date helper)**: `416eaa1bcd` merges upstream `22f3fe41fb..b4436502e0` (`1,226` commits / `769` non-merge; `1,023 files changed, +100,089 / -8,255`, `6` conflicts resolved, `34` dual-modified kept files; `dropped_upstream = 0`, `lost_fork = 0`). Both `crates/ui-contract/src/runtime/windows.rs` and `crates/ui-test-kit/src/windows.rs` now match `b4436502e0` with `0` diff. Twelve post-merge repairs (`b0322cdc3b`..`d9ca93445f`) box recursive `ui-contract` frames (`opt-level=1` dev profile), scope `gives_width()` shrinking to `content_in_bar` bodies, and add `pub(crate) fn dates(env: &Env)` under `#[cfg(feature = "screen-testing")]` without `OnceLock` in `craft-artcraft-ui`. All four verification suites pass on `d9ca93445f` (`157` design-lint, `9,131 + 179` fork, `clippy` exit 0, `36,555` workspace tests; `59.09s / 409.33s / 12.92s / 2,330.37s`). PhotoCraft `v1.7.6` (`f66bbdc85a`) pins `d9ca93445f` across `48+2` manifest refs (`121` `Cargo.lock` entries).
- **Upstream Sync `v1.3.9` (`runtime::windows` modal lift/viewport alignment & `Windows::new()` CI harness parity)**: `cbf55b9b32` merges upstream `c3fb99ac7c..22f3fe41fb` (`494` commits / `305` non-merge; `488 files changed, +77,509 / -3,168`, `1` conflict resolved in `crates/font-manager/src/picker/rows.rs`, `18` dual-modified kept files; `dropped_upstream = 0`, `lost_fork = 0`). Five post-merge repairs (`383764f362`, `1a016d4fe7`, `323e5e619a`, `403032a594`, `4a1ac23d32`): deduplicate upper lifted modal paint in `crates/ui-contract/src/runtime/egui/areas.rs:775` (`shapes_above`), include modal-blocked non-document tool palettes in `crates/ui-contract/src/runtime/windows/host.rs:528` (`viewports_at`, releasing the `PerViewport<Record>` borrow before `overlay::modal_elsewhere`), clarify tuple return inference in `crates/ui-contract/src/runtime/windows/lift.rs:389` (`keep_paint_above_modals`), and align `Windows::new()` in `crates/ui-test-kit/src/windows.rs:519` on Windows hosts with upstream `ubuntu-latest` CI (`Os::Linux` / `Caps::native(Os::Linux)`). `egui_fork::REV = 3825167ffcd80f99c1c72993f084d7cd86c50ba9`, `winit = 60d49bec0ab21a0f085dd0f89587771d42fdeda4`. All four verification suites pass on `4a1ac23d32` (`115` design-lint, `8,611 + 179` fork, `clippy` exit 0, `34,919` workspace tests; `86.18s / 1,025.78s / 55.75s / 3,826.40s`; job `20261224-173017-craftlibs_all-9c89e9`). PhotoCraft `v1.7.5` (`669271e9cf`) pins `4a1ac23d32` across `48+2` manifest refs (including `craft-haptics`, `119` `Cargo.lock` entries).

---

## 2. Upstream Divergence Matrix

| Crate | Modified Files | Core Issue in Upstream | Fork Technical Resolution | Status / Upstream Alignment |
|---|---|---|---|---|
| **`craft-ui-contract`** | `src/runtime/egui/access.rs`<br>`src/runtime/egui/plugin.rs` | UIA adapter crashes with abort on Windows when `Node::controls()` unwraps IDs missing from current update (Issue `photocraft#15597`). | Prunes dangling control relation IDs in `output_hook` so only nodes carried in the current update packet are referenced. | Adopted upstream via PR #2328 / #2239. |
| **`craft-ui-contract`** | `src/runtime/windows.rs` | Synthesised lost-button releases cancelled injected/harness drags and touch contacts on Windows. | Previously carried fork's `Record::os_reported` guard (`v1.2.0`). Retired in `v1.2.3` (`8f00aad601`) once upstream introduced `follow_touch` / `touching` and `injected::held_button`. | Retired in favour of upstream (`8f00aad601`; 1-line `synthesized_releases` doc comment restored in `v1.4.0` `416eaa1bcd`, `0` diff vs `b4436502e0`). |
| **`craft-ui-contract`** | `src/runtime/egui/response.rs`<br>`src/runtime/focus/policy.rs`<br>`src/runtime/keys/route.rs`<br>`tests/it/runtime/activation.rs` | Focused widgets intercept `Space` as an activation key (`activate_on_space`), hijacking canvas Hand/Pan tool and firing menu items (e.g. File dropdown). | Configures `activate_on_space: false` on click-sensing roots; pointer default sets `ActivateKeys::Enter`; routes unopted Space to `PressRoute::Free`. | Fork baseline; PR #2239. |
| **`craft-ui-panels`** | `src/rails/flyout.rs`<br>`tests/it/focus/roving.rs` | Blanket Space suppression would disable keyboard activation of rail buttons. | Explicitly declares `const KEYS: KeyUse = KeyUse::of(Input::Pointer).with_space_activation();` on `FlyoutButton` and `Button`. | Fork baseline (`v1.3.3` verified). |
| **`craft-pages`** | `src/ui/reading.rs`<br>`tests/it/views.rs` | Blanket Space suppression originally disabled keyboard column turning in `ReadingView`. | Explicitly configures `ActivateKeys::Both` on `ReadingView` and adds verified screen test. | Fork baseline (`162` `screen-testing --lib` tests passing in `v1.3.3`). |
| **`craft-ui-widgets`** | `src/buttons/link.rs`<br>`src/pickers/select.rs`<br>`tests/it/text/selectable.rs` | Focused `SelectableText` (`Input::Text`) blocks `is_plain()` chords via `TypingRule::PlainKeysWait`, while Windows reserves `Cmd+Escape` (`Ctrl+Escape`). | Keeps `Select::with_space_activation()` alongside `enter_submits`, and tests modified Escape with cross-platform non-reserved `Cmd+Alt+Shift+Escape` (`b095a51cf3`). | Fork + upstream aligned (`v1.3.3` verified). |
| **`craft-print`** | `src/ui/mod.rs` | Transient empty printer enumeration from system spooler clears the remembered/default printer setting. | Added non-empty slice guard before clearing remembered printer settings. | Fork baseline (`craftlibs_fork_tests` passing in `v1.3.3`). |
| **`craft-font-manager`** | `src/picker/rank.rs`<br>`src/picker.rs`<br>`src/picker/rows.rs`<br>`tests/it/picker.rs` | Missing CJK classification (Mincho, Gothic, Maru Gothic, Kaisho, Pop); non-parity Japanese font names; missing Kana sample; classifier collisions (`WindSong` classified as Serif, `Pop Script` as Handwritten). | Implements CJK heuristics with strict precedence; foundry-prefixed Song checking; localized family-name records (`localized_families`; the Japanese/Korean override was retired in `f59cd08e953a`); Kana sample preview; `RowText { text, auto }` style-row threading (`6ffe1cfb8c`); `localized_families` fallback in `rank.rs`. | Fork baseline (`craftlibs_fork_tests` passing in `v1.3.3`; `0`-diff upstream font sync downstream). |
| **`craft-psd`** | `src/merged.rs` | 8-bit PSD documents with empty primary layer info carry layer info in global `Layr` blocks; a zero layer count prematurely stopped scanning before reading `Mt16` transparency markers. | Evaluates negative count in global `Layr` block as merged transparency; allows zero layer count to fall through to global tagged blocks (`Mt16`, `Mt32`, `Mtrn`, `MTrn`). | Fork baseline (`craftlibs_fork_tests` passing in `v1.3.3`). |
| **`craft-zip`** | `src/guard.rs` | Stubs or self-extracting prefixes exceeding 64KiB shift EOCD64 and central directory headers outside the fixed trailing buffer window, bypassing entry count guards. | Implements bounded 64KiB chunked scanning (`scan_offsets`) carrying 3 overlap bytes to discover EOCD64 records across arbitrary offsets. | Fork baseline (`craftlibs_fork_tests` passing in `v1.3.3`). |
| **`craft-audio`** | `src/track.rs` | Upstream added native Vorbis packet decoding (`CodecId::Vorbis`) colliding with fork E-AC-3 / ALAC test ordering. | Keeps E-AC-3 indexing, ALAC sample-rate/cookie checks, and `vorbis_needs_its_feature_and_its_header_packets`; tests `CodecId::H264` as unsupported (`8ef6511224`). | Fork + upstream aligned (`v1.2.4`). |
| **`craft-atomic`** | `src/tests.rs` | `the_recovery_folder_is_flushed_before_the_file_is_written` opens a second read handle (`std::fs::read`) while `lock_for_copy` holds Windows `LockFileEx`. | Inspects destination length via `std::fs::metadata(&p).ok().map(|m| m.len())` asserting `Some(Some(0))` (`086f04bd7f`). | Fork Windows test alignment (`v1.2.4`). |

---

## 3. Deep Technical Analysis & Fix Specifications

### 3.1. AccessKit Dangling Controls Pruning (`craft-ui-contract`)

#### Problem Statement
In `accesskit_consumer`, the implementation of `Node::controls()` unconditionally unwraps every `NodeId` present in the node's relation list:
```rust
// accesskit_consumer / UIA adapter lookup
for id in node.controls() {
    let target = tree.node_by_id(id).unwrap(); // ABORTS if id not in tree update!
}
```
In PhotoCraft running on Windows with UI Automation enabled, clicking top-level menu bar entries (such as **Image**, **Edit**, **Layer**, or **Filter**) triggered an immediate application crash (`photocraft#15597`).

#### Root Cause Analysis
During menu expansion or transition:
1. `crates/ui-contract/src/runtime/access/emit.rs` registers the open popup's ID into the triggering button's `controls` relation.
2. In egui frame passes, menu state reporting and popup node rendering occur across distinct layout phases. A frame's `TreeUpdate` packet frequently carried a button node referencing a popup `NodeId` that was not yet emitted in `TreeUpdate.nodes`.
3. When the Windows UIA bridge inspected the updated tree, `Node::controls()` attempted to resolve the missing popup node, causing an uncatchable panic in the accessibility consumer.

#### Implementation
In `crates/ui-contract/src/runtime/egui/access.rs`:
```rust
pub(crate) fn drop_dangling_relations(output: &mut FullOutput) {
    let Some(update) = output.platform_output.accesskit_update.as_mut() else { return };
    prune_controls(update);
}

fn prune_controls(update: &mut egui::accesskit::TreeUpdate) {
    let ids: std::collections::HashSet<egui::accesskit::NodeId> = 
        update.nodes.iter().map(|(id, _)| *id).collect();
        
    for (_, node) in update.nodes.iter_mut() {
        if node.controls().iter().all(|id| ids.contains(id)) {
            continue;
        }
        let kept: Vec<egui::accesskit::NodeId> = 
            node.controls().iter().copied().filter(|id| ids.contains(id)).collect();
        node.set_controls(kept);
    }
}
```
In `crates/ui-contract/src/runtime/egui/plugin.rs`:
```rust
pub(crate) fn output_hook(output: &mut FullOutput) {
    access::drop_dangling_relations(output);
}
```
Adopted upstream in PR #2328.

---

### 3.2. Canvas Space-Key Hand Tool Preservation (`craft-ui-contract` & Downstream Crates)

#### Problem Statement
In canvas applications, holding `Space` temporarily engages the Hand (Pan) tool. In upstream `craft-libs`, any UI widget holding keyboard focus treated `Space` as an activation key (`ActivateKeys::Both`), causing `Space` over the canvas to activate previously focused buttons or the menu bar's File dropdown.

#### Implementation & Architecture

1. **Root Interaction Default (`policy.rs`)**:
   In `crates/ui-contract/src/runtime/focus/policy.rs`:
   ```rust
   Input::Pointer => (KeepKeys::None, ActivateKeys::Enter, OwnerClass::Widget),
   ```
   Pointer controls default to `ActivateKeys::Enter`.

2. **Framework Synthetic Click Suppression (`response.rs`)**:
   In `crates/ui-contract/src/runtime/egui/response.rs`:
   ```rust
   let options = egui::InteractOptions { activate_on_space: false, ..Default::default() };
   ```

3. **Key Route Dispatch (`route.rs`)**:
   In `crates/ui-contract/src/runtime/keys/route.rs`:
   ```rust
   None if press.key == Key::Space && plain && stop.keys.space_activates => PressRoute::Space,
   ```
   Unopted controls fall through to `PressRoute::Free`, keeping Space available for the canvas Hand tool.

4. **Preserved Opt-In for Buttons (`flyout.rs`, `button.rs`)**:
   In `crates/ui-panels/src/rails/flyout.rs`:
   ```rust
   impl<T: Value + 'static> Component for FlyoutButton<'_, T> {
       const ROLE: Role = Role::BUTTON;
       /// Space runs the face's command as a tap does: the focus has no held press, so it opens no flyout.
       const KEYS: KeyUse = KeyUse::of(Input::Pointer).with_space_activation();
       const SHOWS_LABEL: bool = false;
   ```
   `Button` and `FlyoutButton` explicitly configure `.with_space_activation()` to ensure intentional keyboard button presses continue to fire on Space release.

---

### 3.3. Resilient Remembered Printer Retention (`craft-print`)

In `crates/print/src/ui/mod.rs`, the listing's two outcomes are kept apart (`State::poll`, lines 265-288):

```rust
Ok(printers) => {
    self.printers = printers;
    let gone = matches!(&self.settings.destination, Destination::Printer(name) if !self.listed(name));
    if gone {
        let fallback = self.printers.iter().find(|p| p.default).or(self.printers.first());
        self.settings.destination = Destination::Printer(fallback.map(|p| p.name.clone()).unwrap_or_default());
    }
    self.message = self.printers.is_empty().then_some(Feedback::NoPrinters);
    self.discovery = None;
}
Err(TryRecvError::Disconnected) => {
    self.printers.clear();
    self.message = Some(Feedback::DiscoveryFailed);
    self.discovery = None;
}
```

A **failed** listing (the worker closes without an answer) keeps the remembered destination: the panel
reports `DiscoveryFailed` and changes nothing. A **successful** listing that names no printer is a
system with no printers: the destination becomes an empty printer name (or the default/first when the
list is not empty), and the panel reports `NoPrinters`. The field is `settings.destination`, a
`Destination::Printer(name)` or Save as PDF, not a plain `settings.printer`.

---

### 3.4. CJK Typographical Classification & Localization (`craft-font-manager`)

In `crates/font-manager/src/picker/rank.rs`:
- **Foundry-Guarded Song / Mincho Classification**: `is_cjk_song(word)` requires foundry prefixes (`st`, `fz`, `hg`, `hy`, `df`, `gb`, `sim`, `adobe`, `noto`) to prevent Latin script collisions (such as `WindSong`).
- **Classifier Precedence**: Evaluates Script markers before `Hei` / `Pop` / `Maru` so that `Pop Script` and `Xhei Script` correctly categorize as `FontClass::Script`.
- **Localized Family Names**: upstream `shown_name(info, family, language, english)` lists a family by its record in the interface language unless the English-names preference is on or the interface language is `en` (`if english || primary(language) == "en" { return family }`); `localized_families` stays in the catalog for the classification fallback (`read_traits` / `classify`). The fork's Japanese/Korean force-localized override (`shown_localized`) was retired in `f59cd08e953a` (2026-12-18) to follow upstream photocraft `#10321`.
- **Kana Sample Preview**: Supplies canonical `const KANA_SAMPLE: &str = "\u{3042}\u{3044}\u{3046}\u{3048}\u{304A}";` ("あいうえお").

---

### 3.5. Merged PSD Layer Transparency & Layr Block Handling (`craft-psd`)

In `crates/psd/src/merged.rs`:
```rust
// The count's sign is the marker itself: negative means the first alpha channel holds the merged
// transparency. A count of zero has no layer records, so the global tagged blocks that follow can
// still carry one (Mt16/Mt32) and the scan below reaches them; a positive count would need every
// record parsed to find them, which this scan does not do.
let count = layer.get(at..at + 2).map(|b| i16::from_be_bytes([b[0], b[1]]));
if count.is_some_and(|count| count < 0) {
    return true;
}
if count.is_none_or(|count| count != 0) {
    return false;
}
...
// `Layr` is the same layer info in the global blocks (an 8-bit document whose primary layer info is
// empty), and its count is signed the same way.
if matches!(key, b"Lr16" | b"Lr32" | b"Layr") && layer.get(at..at + 2).is_some_and(|b| i16::from_be_bytes([b[0], b[1]]) < 0) {
    return true;
}
if matches!(key, b"Mtrn" | b"MTrn" | b"Mt16" | b"Mt32") {
    return true;
}
```
Ensures 8-bit documents with empty primary layer info correctly read merged transparency from `Layr` blocks, and documents with zero layer counts fall through to check `Mt16`/`Mt32`.

---

### 3.6. Large ZIP Archive EOCD64 Scanner & Zip-Bomb Protection (`craft-zip`)

In `crates/zip/src/guard.rs`:
```rust
fn scan_offsets<R: Read + Seek>(reader: &mut R, from: u64, to: u64, needle: &[u8; 4]) -> std::io::Result<Vec<u64>> {
    const CHUNK: u64 = 64 * 1024;
    let mut found = Vec::new();
    let mut at = from;
    let mut carry: Vec<u8> = Vec::new();
    while at < to {
        let len = usize::try_from(CHUNK.min(to - at)).map_err(|_| std::io::Error::from(std::io::ErrorKind::InvalidData))?;
        let mut buf = vec![0u8; len + carry.len()];
        buf[..carry.len()].copy_from_slice(&carry);
        reader.seek(SeekFrom::Start(at))?;
        reader.read_exact(&mut buf[carry.len()..])?;
        let base = at - carry.len() as u64;
        for (i, _) in buf.windows(4).enumerate().filter(|(_, window)| *window == needle) {
            found.push(base + i as u64);
        }
        let keep = buf.len().saturating_sub(3);
        carry = buf[keep..].to_vec();
        at += len as u64;
    }
    Ok(found)
}
```
Scans archives in bounded 64KiB chunks with 3-byte carry buffers across boundaries, ensuring that packages with self-extracting stubs or headers exceeding 64KiB reliably find `EOCD64` records and enforce entry limits.

---

## 4. Verification & Quality Assurance Suite

All changes are validated using the MSVC x64 developer toolchain.

### Test Execution Commands

The workspace is built with the MSVC x64 toolchain; every command below runs from the repository
root. The eight crate commands are a focused check; the **workspace** check is a separate command,
and only it covers every crate:

```powershell
cargo nextest run --workspace --no-fail-fast
```

```powershell
cargo nextest run -p craft-ui-contract
cargo nextest run -p craft-ui-canvas
cargo nextest run -p craft-ui-widgets
cargo nextest run -p craft-ui-panels
cargo nextest run -p craft-font-manager
cargo nextest run -p craft-print
cargo nextest run -p craft-psd
cargo nextest run -p craft-zip
```

### Measured Test Results

Measured on 2026-11-27, on the review commit `ffbb41783`, MSVC x64, Windows:

- The eight crates this specification covers, together: **647 passed; 0 failed**.
- The whole workspace on the merge commit `9943f69ee`: **18,724 tests, 18,723 passed, 63 skipped, 1
  failed**. The failure is upstream's own `craft-xlsx xlsb::formula::tests::a_long_chain_of_strings_stays_within_the_depth_bound`,
  which builds a 256 KiB thread for 4,096 chained strings: it aborted in 2 of 5 `cargo nextest run`
  runs here, passed 5 of 5 under `cargo test`, and passed 5 of 5 with the stack raised to 2 MiB in a
  probe that was reverted. The fork holds no change to `crates/xlsx`, and upstream's own Workspace
  runs on `next` (`45864885952`, `5d2c8bdcf`) are red as well.
- The whole workspace on the review commit `ffbb41783`: **18,724 tests, 18,722 passed, 63 skipped,
  2 failed** (527.7 s). The second failure there is `craft-video av1_decode::oracle_inter::inter_gops`,
  which generates the same fixture as the draft-mode trial when the fixture directory is cold; it
  passed 3 of 3 runs once warm, measured straight after.
- `cargo nextest run -p craft-design-lint`: **28 passed; 0 failed**.
- `cargo fmt -- --check`: exit 0. `cargo clippy --workspace --all-targets -- -D warnings`: exit 0.

---

## 5. Automated Synchronization & Fork Preservation Protocol (Current `main` Status: `v1.4.2`)

> **Branch note:** `storytold/craft-libs` retired `next` (see §8); both `upstream` and `fork` track `main` (`3355070129..baecf376e7` merged at `6c2f8be28e`, verified code `d07d6f8530`, `4` conflicts resolved, `dropped_upstream = 0`, `lost_fork = 0`). Automated sync runs through the `photocraft_sync` MCP server `v2.27.1` (16 tools: 15 canonical + single-call `photocraft_release_finalize`; including `v2.27.0`/`v2.27.1` fork-only `v[1-9].Y.Z` max-semver `ussoewwin` tag selection + `--no-tags` on all upstream fetches, fail-closed deletion-safe `commit_fix` staging + pre-commit `rustfmt` (`auto_fmt=true`, inline-test-span rollback, and index reset on post-stage errors), `[toolchain]` preflight + failed-stage-aware `<merge>^2` `HEAD` `_diagnose_stale_toolchain_clippy`, and `_diagnose_dirty_parity_checklist`, on top of `v2.23.0`–`v2.26.3` safeguards), runs `craftlibs_all` -> `photocraft_all` with reactive waiter `wait_job.py` (built-in Win32 hang watchdog, 24h anti-polling cap, `DOUBLE-WORK REFUSED`, `PHOTOCRAFT MERGE BLOCKED` on pin skew, `state/active-round.json` `NO-STOP` enforcement, automatic Windows GCM `manager` fallback in `run_git_push` on `workflow` scope refusal, mechanical `fork_marker_registry_sync` README/MCP 1:1 drift guard, and `product_guard.ps1` `< 50%` truncation-only repair guard with pure-.NET `Get-FileSha256` and `$ErrorActionPreference = 'Stop'`), deploys `~/.cargo/bin/photocraft-cli.exe` via `.old.<ts>.<pid>` rotation with sequential stdio JSON-RPC `fork_e2e` verification (passing `--automation-read-root` and `--automation-write-root`), falls back to `<merge>^1..<merge>` in release-note conflict scaffolds, runs the MCP/gap-closing and `workspace_ui`/`workspace_dock` test pack in `photocraft_targeted_tests`, and enforces all 26 PhotoCraft fork markers across preflight, photocraft merge, job start, and release publish.

To guarantee that continuous synchronization with official upstream (`storytold/craft-libs:main`) never degrades, overwrites, or strips fork capabilities, automated integration tools must enforce the following non-negotiable policies:

1. **`crates/zip` Non-Upstream Protection**:
   `crates/zip` is a customized fork crate carrying `scan_offsets` EOCD64 chunked scanning. It must NEVER be added to `upstream_only_prefixes` or wiped via `git checkout --theirs`.
2. **Keyboard Associated Constants Preservation**:
   In `crates/ui-panels/src/rails/flyout.rs` and `crates/ui-widgets/src/buttons/button.rs`, the associated constant:
   ```rust
   const KEYS: KeyUse = KeyUse::of(Input::Pointer).with_space_activation();
   ```
   is mandatory. It ensures keyboard activation for rail buttons without sacrificing canvas Space-key Hand/Pan tool isolation. It must NEVER be removed when cleaning up obsolete UI hooks.
3. **Conflict Resolution Review, One Hunk at a Time**:
   A conflict hunk carrying a known active fork identifier (`drop_dangling_relations`, `prune_controls`, `activate_on_space`, `with_space_activation`, `space_activates`, `ActivateKeys::Enter`, `PressRoute::Space`, `PressRoute::Free`, `!self.printers.is_empty()`, `KANA_SAMPLE`, `RowText`, `is_cjk_song`, `shown_name`, `localized_families`, `has_saved_placement_size`, `start_size`, `Layr`, `Mt16`, `Mt32`, `Mtrn`, `MTrn`, `scan_offsets`, `EOCD64`, `carry`) is a hunk to read, not one to resolve with `ours`. Each such hunk is resolved with both sides kept where they change different things, and with the fork's side only where the upstream change is already present or contradicts a fork rule. (`Record::os_reported` in `crates/ui-contract/src/runtime/windows.rs` was retired in `v1.2.3` `8f00aad601` in favor of upstream `follow_touch` / `injected::held_button`; upstream's doc-comment line above `synthesized_releases` was restored in `v1.4.0` merge `416eaa1bcd`, returning `runtime/windows.rs` to `0` diff vs `b4436502e0`.)
4. **Pre-Push MSVC Verification Gate**:
   Prior to pushing synchronized commits to `fork/main` or tagging releases, `craftlibs_all` must pass all 4 stages under MSVC x64 (`v1.4.2` baseline `d07d6f8530`: `craftlibs_design_lint` `217 passed, 0 failed` (`133.67s`), `craftlibs_fork_tests` `10,278 passed` + `191` `craft-pages` (`1,099.31s`), `craftlibs_clippy` exit `0` on `rustc 1.101.0` (`679.32s`), `craftlibs_workspace_tests` `40,506 passed, 16 slow, 85 skipped, 0 failed` (`5,978.01s`); prior `v1.4.1` baseline `12413c88fc`: `177` / `9,676+182` / clippy `0` / `38,344`).

---

## 6. The 2026-11-27 Round and the Review of #2239

### 6.1 What was merged

- **craft-libs:** `upstream/next` at `ea14416aa`, 39 commits (21 of them change commits) over
  `e17227177`, merged in two steps (7 commits as `3bfa373f2`, 32 as `9943f69ee`). `upstream/next` is
  an ancestor of the merge commit and the branch stands 0 behind it.
- **photocraft:** `storytold/photocraft` `main` at `eff5ee712`, 50 commits (27 change commits) over
  `f0205ae33`, merged as `567c02af5`.
- **Three-way audit of both merges** (merge base against each parent): 0 of 52 and 0 of 12 upstream
  files dropped; 0 of 190 and 0 of 58 fork files dropped. The 10 photocraft files both sides touched
  keep every added line of both (255 upstream, 490 fork). Fork-only files: 87 (photocraft), 8
  (craft-libs), unchanged by the round.

### 6.2 Two conflicts, and how they were resolved

- `crates/menu/src/mac.rs`: upstream `76322b729` keeps `std::time::Instant` behind a
  `contract/motion` marker and registers the site in `design/exceptions/craft-menu/crate.toml`. The
  fork's `design/exceptions/craft-menu/mac.toml` named the same site, so with both entries the lint
  reported `exception/stale` for each file (one claimed two sites where one exists, the other one
  where none was left). The fork's entry is removed; the lint reports 28 passed.
- `crates/ui-panels/src/dialog/prompt.rs`: upstream's `#[prop(vis = "pub(super)")]` includes the
  fork's plain `#[prop]`; upstream's line is kept and the hand-written setter stays gone.
- photocraft's two conflicts (the Remove command's trials and the tool menu) keep both sides, recorded
  in that repository's `md/2026-11-26-merge-code-02-fork-code.md`.

### 6.3 The release this round cut

- **photocraft `v1.4.1`** names `05bfd9290`; the release body is 60,488 B and was read back from the
  API and compared with its notes file byte for byte (identical).
- **craft-libs `v1.0.9`** names `4e60ec45f`; the body is 76,202 B, read back and identical.
- Both passed the pre-release gate before tagging, and both releases are published (draft false).

### 6.4 The eleven review findings, each checked against the tree

Fixed in `ffbb41783`:

| # | Finding | What changed |
|---|---|---|
| 1 | `crates/automation/tests/it/control.rs:206` — the blank line ended the request head before `Host` and `Content-Length` | The head is built whole (request line, `Host`, `Content-Type`, `Content-Length`, blank line) and written in one call, so the trial sends a valid browser POST before it checks the refusal; the body follows afterwards |
| 3 | `crates/draw/src/ui/pen/bezier/model.rs:336` — a `contract/no-global-state` marker the lint cannot use | Marker removed, and `design/exceptions/craft-draw/bezier.toml` with it; the explanation stays as an ordinary comment |
| 4 | `crates/font-manager/src/picker/rank.rs:137` — the Kana sample replaced an explicit `preview_text` | `sample_text` and `draws` take whether the text is the automatic sample; the Kana sample applies only then, and a host's `preview_text` is kept in every row |
| 5 | `crates/mesh/src/obj.rs:542` — the doc linked the private `token` | The transformation is described inline: whitespace and control characters become `_`, an empty name becomes `material`, duplicates take `_2`, `_3`, case-insensitively |
| 6 | `crates/pages/src/ui/table/edges.rs:340` — `KEYS` listed Enter only | `ActivateKeys::Both`, so Space and Enter both toggle a line part |
| 7 | `crates/pages/src/ui/table/size_picker.rs:147` — the same for the size grid | `ActivateKeys::Both` |
| 8 | `crates/print/src/lib.rs:771` — a failed Unix listing became `Some(empty)` | `printers_via_checked` keeps a failed `lpstat` as `None`; `printers_checked` is what `printer_queues_checked` calls; `printers_via` keeps the empty-list fallback for the public `printers()`, and a successful empty listing is still `Some(Vec::new())` |
| 9 | `crates/zip/src/guard.rs:128` — a failed header read skipped the count check | The read propagates through `io_err`; only a successful read reaches `refuse` |
| 10 | `md/fork-technical-specification.md:258` — the Button path did not exist | Corrected to `crates/ui-widgets/src/buttons/button.rs` |
| 11 | `md/fork-technical-specification.md:262` — the policy resolved every matching hunk with `ours` | Rule 3 now requires one hunk at a time: the identifier marks a hunk to read, both sides are kept where they change different things, and `ours` is used only where the upstream change is already present or contradicts a fork rule |

Not changed, with the measurement that decided it:

| # | Finding | Measurement |
|---|---|---|
| 2 | `crates/captions/src/ass.rs:221` — the claim that libass 0.17.3 renders `a\{\i0}b` as `a{\i0}b` | Six variants were written to one ASS file and converted to SRT with ffmpeg 7.1 (the libass build this project's tests and ffmpeg use on the machine measured): `A\NB` came back as a line break; **`A\{\i0}NB` came back as `A\NB`**, the backslash kept and the tag invisible; `A{\i0}\NB` came back as a line break; `A\\NB` came back as one backslash and a line break; `A＼NB` (fullwidth) came back as the fullwidth character; `A\xB` came back as `A\xB`. The current encoding therefore behaves as intended on the renderer in use, and the round-trip trials (`literal_backslashes_survive_ass_round_trip`, `ffmpeg_reads_what_we_write`) fail if it is changed to the fullwidth character (647 passed became 645). The finding is not applied here; a libass version that behaves differently would need its own measurement before changing the encoding |

### 6.5 What is not proven

- The macOS and Linux legs were not run (this is a Windows machine).
- The one failing test above is upstream's; it is reported, not fixed, because the fork holds no
  change to that crate and a change there would be the fork's own, not upstream's.

## 7. The second round of 2026-11-27

`next` took 13 upstream commits over `ea14416aa`, to `a46af76c7`, as `b3e81eb46`; no file conflicted,
and 0 of 9 upstream files and 0 of 52 fork files were dropped against the merge base.

- **Space activates on the release.** `PressRoute::Space` holds the stop (`space_held::hold`) and the
  pass carrying the release activates it once; the input hook no longer defers a press for its release,
  which had returned the same pair on every pass and stalled the viewport. Enter stays immediate.
- **A failed CUPS listing is a failure.** `output_within_full` returns the exit status and stderr, and
  the listing is `None` on a failed exit unless it is the driverless-only answer; a successful empty
  listing stays an empty list.
- **Upstream's own design-lint red is exempt, as its precedent exempts it.** `4062c6aa1`'s literal
  `4.0` in `crates/ui-panels/src/dialog/trials.rs` gets `test/literal-size` in `design-lint.toml` and
  one exception entry in `design/exceptions/craft-ui-panels/dialog.toml`; the lint reports 28 passed.
- **The measurements.** 18,729 tests run, 18,728 passed, 63 skipped, 1 failed (upstream's `craft-xlsx`
  stack test, section 4); format and clippy exit 0.


## 8. The third round of 2026-11-27

`storytold/craft-libs` `9524262a8` — 646 commits over the fork's base — merged into `main` as
`0a6889c09`'s parent history with no conflict, fork files kept, `behind 0`.

Upstream retired the `next` line in the same period: `next` at `a46af76c7` is an ancestor of
`9524262a8` and the branch no longer exists, so both repositories follow `main` only. The fork's
branch was renamed from `next` to `main` at the same commit, and the specification's branch
references follow it.

- **The fork's rules on the new API.** `printers_via_checked` keeps the listing's exit status and
  stderr inside one absolute deadline; `PressRoute::Space` holds through `space_held::hold` and
  collects the release outside the target branch; the Space release no longer requires a modifier,
  so releasing with Shift down cannot leave a record held; `host_words` returns to
  `Region::system()`, and the date picker's trial reads its weekday headings from
  `DateFormat::new(&Region::system())`; `rank.rs` counts CFF drawing commands through skrifa's
  `OutlinePen` instead of treating an empty CharString as ink.
- **The stale design-lint exemptions are gone.** Upstream rewrote the dialog trial the previous
  round's exemptions named, so they covered zero sites (`exception/stale`). Both entries were
  removed and the empty `dialog.toml` restored; the lint reports 28 passed.
- **The 8-bit RGBA oracle reads the format FFmpeg decodes consistently.** FFmpeg's own ffv1 round
  trip of the same 8-bit RGBA frame leaves 2,073 of 4,608 alpha samples one level apart between its
  `bgra`/`rgba` and `gbrap` outputs; FFmpeg 7.1's ffv1 encoder lists no 8-bit `gbrap`. That one case
  now asks for `rgba` and compares `raw_bytes_interleaved`; the other cases keep the planar compare.
- **The formula printer left the call stack.** `xlsb::expr::write_expr` recursed once per nesting
  level, and `a_long_chain_of_strings_stays_within_the_depth_bound` builds thousands of levels on a
  256 KiB thread, aborting with 0xC00000FD. A staged probe over six runs put the abort after
  `decode`, inside `print`. `write_expr` now walks an explicit stack of nodes, operator text and
  single characters; `write_args` went with it.
- **The measurements.** 19,445 tests run, 19,445 passed, 66 skipped (542.4 s); `craft-xlsx` 110
  passed; the FFV1 trial 18 passed; format and clippy exit 0; design lint 28 passed. Three
  `--all-features` failures in `craft-video` (`h264_encode::high10_oracle`,
  `hevc_decode::conformance::bframes`, `draft_mode_changes_only_flagged_non_reference_pictures`) fail
  identically on the tree from before this round's changes, and the release gate runs the default
  features.

> Paths reviewed `2026-12-30` against `v1.4.2` (`d07d6f8530` / docs `9f2e2143db`). The paths in sections 6–8 above reflect what existed when those historical round notes were written; current workspace deltas are tracked in `CHANGELOG.md` (`v1.4.2`) and in `photocraft`'s `md/2026-12-30-merge-code-01-craft-libs.md`:
> - `design/exceptions/craft-draw/bezier.toml` -> removed upstream when the exception site was removed
> - `design/exceptions/craft-menu/mac.toml` -> removed upstream when the exception site was removed
