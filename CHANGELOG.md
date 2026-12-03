# Changelog

All notable changes to this project are documented here. The format follows
[Keep a Changelog](https://keepachangelog.com/en/1.1.0/), and the project
adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [Unreleased]

## [0.2.1] - 2026-12-03

Dropdowns open without hiding the options above the selection.

### Fixed

- A `Select` that opens on its selection no longer scrolls that option to
  the top of the list, hiding the options above it. When every option fits,
  the list is not scrolled; when it must scroll, the selection is centered.
  Lists in selects, menus, combo boxes and the command palette never leave
  empty rows below their last option, and jumps (Home, End, paging,
  type-ahead, wrapping around) center their target, while arrow steps still
  scroll one row at a time.
- A `Select` without a selection opens with its first option highlighted,
  so Enter picks it; before, nothing was highlighted until an arrow key.

## [0.2.0] - 2026-12-03

Screens laid out in CROL data files, with hot reload; the shipped themes
bundled in the library. Key chords with a modifier now ignore a letter's
case, and fitted stack children are measured at every render: see Changed.

### Added

- **Screens in data files** (feature `ui-files`): the `ui` module lays out
  screens from CROL data files, in the spirit of Qt's `.ui` files.
  `UiFile::open("app.ui.crod")?.screen("main")?` builds a `Screen`, a
  component that draws the screen's `layout`; `Screen::get::<TextInput>("name")`
  returns the component under a key to wire behaviour to, and
  `Screen::bind("workers", component)` fills a `Slot` with a component of
  your own. A child is `@name`, a component of the same screen, or a node
  written in place. The nodes are `Stack`, `Split`, `Panel`, `Tabs`,
  `TextInput`, `List`, `Label`, `Badge`, `Button`, `ProgressBar`, `LogView`,
  `KeyHints`, `MenuBar` and `Slot`. Variants declared with
  `UiFile::variants` give a screen several arrangements
  (`<compact> { ... }`). The schema is published as
  `crate:eventful-ratatui@0.1#ui` for `crol check` and the CROL language
  server.
- **Reloading screens**: `Screen::reload(&file)` applies an edited UI file
  to a screen in use, `Screen::watch(interval)` does so whenever the file
  changes on disk, and `Screen::set_variants` switches arrangement.
  Components with a key keep their instance, state, focus and event
  connections; only the fields the file changed are set; nodes written in
  place are built anew. A file that fails to load changes nothing.
  `Reload` lists the keys added, removed and replaced, and
  `Screen::take_watch_reload` gives that for the reloads `watch` did. The
  selected page of `Tabs` stays selected when pages are added, removed or
  moved around it.
- Setters for a component in use, which reloading is built on:
  `Stack::set_direction`, `set_spacing` and `push_fit`; `Split::set_direction`,
  `set_first`, `set_second` and `set_min_size`; `Panel::set_padding` and
  `clear_child`; `Tabs::push` and `clear`; `TextInput::set_placeholder`,
  `set_password` and `set_max_chars`; `List::set_vim_keys` and
  `set_multi_select`; `Label::set_muted`, `set_wrap` and `set_alignment`;
  `Badge::set_tone` and `set_solid`; `LogView::set_wrap` and
  `set_max_lines`; `MenuBar::clear`.
- The `dashboard` example is laid out in a UI file,
  `examples/dashboard/ui/dashboard.ui.crod`, which it watches: edit and save
  the file while the example runs. A narrow terminal gets its `<compact>`
  arrangement.
- **Bundled themes**: the shipped themes are part of the library, so apps
  no longer need the `themes/` directory on disk: `ThemeFile::neutral`,
  `catppuccin`, `gruvbox`, `nord`, `one` and `tokyo_night`, and
  `ThemeFile::bundled` for all of them.
- **One theme**: One Dark and One Light, after Atom's themes that Zed and
  VS Code carry on, as `themes/one.crod` and `ThemeFile::one`.
- `THIRD-PARTY-NOTICES.md`, crediting [ratcn](https://github.com/kristoferlund/ratcn),
  whose visual design the components follow and whose theme colors and tuning
  several themes use, and the color schemes the themes are built on. The
  crate packages now also contain the license texts.
- Doctest examples for every component and core entry point, and fuller
  documentation throughout.

### Changed

- `Stack::fit` measures its child at every render instead of once when
  it is added, so the child's size follows its content and the width it
  gets: a wrapping label takes more rows in a narrower terminal. The child
  is offered the stack's real width (or height) rather than unlimited space
  across. `Stack::push_fit` does the same for a stack in use.
- crol 0.5 instead of 0.3. Theme files load as before.
- The schema references in the bundled themes and the docs name
  `crate:eventful-ratatui@0.2`. Theme files that name `@0.1` still load;
  the reference only tells `crol check` and editors which schema to use.
- `Tabs::selection` is the last page's index when the selection is past the
  end, which it can be now that pages can be replaced.
- **Key chords**: with a modifier other than shift, a letter's case is
  ignored, so `"Ctrl+S"` is ctrl+s rather than ctrl+shift+s; write
  `"ctrl+shift+s"` for that. A capital letter on its own still means shift
  (`"G"`). `KeyChord`'s `Display` writes `ctrl+shift+s` instead of `ctrl+S`,
  and `#[key_events]` parses chords the same way.
- **Focus**: a focused component that stops being focusable, like a button
  that is disabled, passes focus to the next focusable component in its
  layer, or clears focus if there is none.

### Fixed

- `Tree::set_roots` clears the selection when the selected node is gone, as
  documented, instead of keeping a stale id.

## [0.1.0] - 2026-11-10

The first release.

### Added

- **The loop**: `run_tui` and the `Tui` builder run a root component on the
  main eventful-rs shard, taking turns with queued calls. Redraw requests from
  any shard (`Invalidate`, `invalidate::invalidate`, `invalidate::after`) are
  coalesced into at most one frame per interval; `Tui::tick` redraws on a
  timer. `quit` ends the loop, and the terminal is restored on return and on
  panic.
- **Components** (default `components` feature): `Button`, `Checkbox`,
  `Switch`, `RadioGroup`, `TextInput`, `TextArea` (with undo), `List`,
  `Table` (sortable), `Tree`, `Tabs`, `Panel`, `ScrollView`, `Split`,
  `Accordion`, `Stack`, `Label`, `Field`, `ProgressBar`, `Spinner`,
  `LogView`, `KeyHints`, `Slider`, `SpinBox`, `Select`, `ComboBox`, `Menu`,
  `MenuBar`, `CommandPalette` (fuzzy search), `Dialog` with `alert`,
  `confirm` and `prompt`, `Toast`, `Badge`, `Chip` and `Breadcrumb`. They
  report through eventful-rs events.
- **Focus**: Tab order follows render order; keys go to the focused component
  and bubble through its parents to the root.
- **Mouse** (`Tui::mouse`): events go to the component under the pointer and
  bubble; a press captures the mouse until release, and focuses what it
  lands on. Hover is tracked and redraws by itself (`mouse::is_hovered`,
  `mouse::hover_position`, `is_hovered()` on component handles).
- **Overlays**: popups, modals and passive overlays with placement, light
  dismiss, focus restore and an awaitable `Closed`.
- **Key bindings**: `Keymap` with chords like `"ctrl+s"`, and the
  `#[key_events]` attribute, which turns a trait into eventful-rs events
  bound to keys.
- **Themes**: a `Palette` of purpose colors from which focus, hover and
  disabled styles are derived (`Theme::fill`, `well`, `row`, …). The built-in
  theme is generated from the terminal's 16 colors, queried at startup
  (`TerminalColors::query`, `Theme::from_terminal`). Other themes load from
  CROL files with `<dark>` and `<light>` variants (`ThemeFile`,
  `Tui::theme_file`); Neutral, Catppuccin, Gruvbox, Nord and Tokyo Night ship
  in `themes/`, with a schema for `crol check` and editors.
- **Testing**: `testing::Harness` drives a component without a terminal:
  keys, text, paste, clicks, drags, scrolling, hover and timers, with the
  screen as text or cells.
- The `cursor` module, to place the terminal cursor from a component.

[Unreleased]: https://github.com/DreamLogics/eventful-ratatui/compare/v0.2.1...HEAD
[0.2.1]: https://github.com/DreamLogics/eventful-ratatui/compare/v0.2.0...v0.2.1
[0.2.0]: https://github.com/DreamLogics/eventful-ratatui/compare/v0.1.0...v0.2.0
[0.1.0]: https://github.com/DreamLogics/eventful-ratatui/releases/tag/v0.1.0
