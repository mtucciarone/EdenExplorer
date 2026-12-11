# EdenExplorer Architecture and Design Rules

All code changes in this repository must preserve the existing architecture and
design patterns. Before adding a new abstraction, module, helper, or test,
inspect the surrounding code and extend the established pattern rather than
creating a parallel one.

## Repository structure

- `src/core/` contains platform-facing services, filesystem/indexing logic,
  persistence, launch handling, and reusable non-window utilities.
- `src/gui/` contains the egui application, theme system, icon system, and UI
  composition.
- `src/gui/windows/` contains window and dialog UI modules. Keep each window's
  presentation and interaction logic in its focused module; do not move shared
  behavior into unrelated windows.
- `src/gui/windows/windowsoverrides.rs` is the dedicated home for all native
  window-related code: HWND access, window creation/placement, title-bar and
  caption behavior, DPI and monitor handling, native window theming, resize and
  fullscreen overrides, repaint callbacks, and other Win32 window integration.
  Do not add native window APIs or duplicate window-management helpers in other
  modules.
- `tests/` is the dedicated location for repository tests. Keep test cases out
  of production implementation files.

## Testing rules

- Tests must live outside `src`, inside the dedicated `tests/` folder.
- Organize tests under `tests/unit/` or `tests/integration/` according to their
  scope, and include them from the owning production module with a `#[path =
  "..."] mod tests;` declaration when private items must be tested.
- Do not add inline `#[cfg(test)] mod tests` blocks containing test cases to
  files under `src/`. Test-only support code should also remain in `tests/`
  unless the Rust visibility model makes a minimal production-side declaration
  unavoidable.
- Keep tests deterministic and focused on observable behavior. For Windows or
  COM-dependent behavior, follow the existing shared helpers in
  `tests/common/`.
- Run formatting, compilation, and the relevant test suite after changes.

## UI and theme design

- Use `ThemePalette` and the helpers in `src/gui/theme.rs` for colors, sizing,
  radii, typography, and derived visual values. Do not introduce scattered UI
  constants when a palette token or shared helper is appropriate.
- Treat light and dark themes as first-class modes. Any new foreground,
  background, border, or status color must be checked against the surface on
  which it is rendered, including user-customized palette values.
- Preserve the theme serialization format and versioning rules. Adding or
  removing serialized palette fields can reset existing user themes; handle
  migrations deliberately.
- Apply shared egui styling through the existing visual/text override helpers
  instead of modifying individual widgets inconsistently.
- Keep reusable controls and drawing primitives in the existing shared utility
  modules rather than duplicating them in window implementations.

## Icons and assets

- Use `AppIcon` and the helpers in `src/gui/icon_system.rs` for application
  icons. Do not introduce ad-hoc icon glyphs or one-off icon rendering paths.
- Keep bundled fonts, SVGs, and other assets in the established asset locations
  and update the relevant loading or validation code when adding an asset.

## Core and platform boundaries

- Keep filesystem, indexing, launch, persistence, and platform-service logic in
  `src/core/` or its existing utility modules. UI modules should call these
  services instead of embedding duplicate service logic.
- Return errors from fallible platform and filesystem operations. Avoid
  `unwrap()`/`expect()` on runtime paths where the source, target, HWND, or
  external state may have disappeared.
- Keep repaint scheduling and event/debounce behavior explicit and compatible
  with egui's event loop; do not reintroduce unconditional idle repaint loops.
- Preserve the existing separation between UI actions/state and the side
  effects that execute them.

## Change discipline

- Prefer extending an existing module, helper, palette token, or test fixture
  over introducing a competing pattern.
- Keep public APIs narrow and document non-obvious architectural decisions.
- Use `/* ... */` block comments for explanatory comments. Do not use outer doc
  comments or triple-slash comments. Do not attach comments to individual
  functions. Prefer clear names, small focused modules, and self-explanatory
  types. Use a module-level block comment only when it explains an
  architectural constraint that cannot be expressed clearly in code.
- Do not make narrow, one-off code changes that target only a single reported
  use case, machine, screen size, or local environment. Avoid “it works on my
  computer” fixes; address the general behavior and add a regression test for
  the broader contract.
- Do not weaken accessibility, contrast, error handling, or stale-state safety
  to simplify a local implementation.
- Before submitting a change, inspect `git diff`, confirm there are no conflict
  markers, run `cargo fmt --all -- --check`, run `cargo check --all-targets`,
  and run the relevant tests.
