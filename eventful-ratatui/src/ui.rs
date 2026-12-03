//! Screens laid out in CROL data files: the presentation in a file, the
//! behaviour in Rust.
//!
//! A UI file (`.crod`) holds what screens look like and nothing else, in the
//! spirit of Qt's `.ui` files: which containers there are, what they hold,
//! sizes, titles, placeholders. Every key handler, event connection and piece
//! of state stays in Rust, which finds the components by their key.
//!
//! This module needs the `ui-files` feature.
//!
//! ```
//! use eventful_ratatui::{prelude::*, testing::Harness, ui::UiFile};
//!
//! let file = UiFile::from_source("login.ui.crod", r#"
//!     login: Screen {
//!         layout: Panel {
//!             title: "Sign in",
//!             child: Stack {
//!                 direction: Vertical,
//!                 children: [
//!                     (Length(1), @name),
//!                     (Length(1), Label { text: "enter: sign in", muted: true }),
//!                 ],
//!             },
//!         },
//!         +name: TextInput { placeholder: "Name" },
//!     }
//! "#);
//! let screen = file.screen("login")?;
//!
//! // Behaviour is wired in Rust, to components found by key.
//! let name: TextInput = screen.get("name")?;
//! let mut ui = Harness::new(screen, 24, 4);
//! assert_eq!(ui.lines()[0], "╭ Sign in ─────────────╮");
//! ui.key("tab").type_text("ada");
//! assert_eq!(name.text(), "ada");
//! # Ok::<(), eventful_ratatui::ui::UiError>(())
//! ```
//!
//! # The format
//!
//! Each root key of the file is a screen, written `key: Screen { ... }`. A
//! screen has a `layout`, the node the screen draws, and any number of other
//! keys: its components. Every key holds a node, so `layout: @name` is an
//! error; write the node there.
//!
//! - **`@name`** in a place for a child puts the component with that key
//!   there. A screen is a scope: `@filter` names the `filter` of the screen
//!   it is written in, so two screens can each have one. A component can be
//!   placed once.
//! - **A node written in place**, like the `Label` above, has no key. Use it
//!   for what the program never needs to reach: wrappers, static text.
//! - **`+name:`** declares a key, so naming two components the same is an
//!   error instead of the second replacing the first.
//! - Fields with a default can be left out.
//!
//! Everything CROL offers works on top: templates (`pane := { padding: 1 }`,
//! spread with `..&pane`), references, and variants, which give one screen
//! several arrangements. Declare the variants the file may use with
//! [`UiFile::variants`], and pick them with [`UiFile::screen_with`]:
//!
//! ```
//! use eventful_ratatui::{prelude::*, testing::Harness, ui::UiFile};
//!
//! let file = UiFile::from_source("panes.ui.crod", r#"
//!     panes: Screen {
//!         layout: Split { direction: Horizontal, first: @left, second: @right },
//!         +left: Label { text: "left" },
//!         +right: Label { text: "right" },
//!         <compact> { layout.direction: Vertical }
//!     }
//! "#)
//! .variants(["compact"]);
//!
//! let wide = Harness::new(file.screen("panes")?, 21, 1);
//! assert_eq!(wide.lines(), ["left      │right"]);
//! let compact = Harness::new(file.screen_with("panes", ["compact"])?, 21, 3);
//! assert_eq!(compact.lines()[0], "left");
//! assert_eq!(compact.lines()[2], "right");
//! # Ok::<(), eventful_ratatui::ui::UiError>(())
//! ```
//!
//! ## Nodes
//!
//! | Node | Fields | Component |
//! |---|---|---|
//! | `Stack` | `direction`, `spacing` (0), `children`: `[(size, child), ...]` | [`Stack`] |
//! | `Split` | `direction`, `ratio` (0.5), `min` (3), `first`, `second` | [`Split`] |
//! | `Panel` | `title`, `footer`, `padding` (0), `child` | [`Panel`] |
//! | `Tabs` | `pages`: `[Page { title, child }, ...]` | [`Tabs`] |
//! | `TextInput` | `placeholder`, `password` (false), `max_chars` | [`TextInput`] |
//! | `List` | `vim_keys` (false), `multi_select` (false) | [`List`] |
//! | `Label` | `text`, `muted` (false), `wrap` (false), `alignment` (`Left`) | [`Label`] |
//! | `Badge` | `text`, `tone` (`Primary`), `solid` (false) | [`Badge`] |
//! | `Button` | `label`, `kind` (`Secondary`), `size` (`Small`) | [`Button`] |
//! | `ProgressBar` | `label` | [`ProgressBar`] |
//! | `LogView` | `wrap` (false), `max_lines` (10000) | [`LogView`] |
//! | `KeyHints` | `hints`: `[("keys", "action"), ...]` | [`KeyHints`] |
//! | `MenuBar` | `menus`: `[Menu { title, items }, ...]` | [`MenuBar`] |
//! | `Slot` | none | [`Slot`] |
//!
//! `direction` is `Vertical` or `Horizontal`. A size is one of ratatui's
//! [`Constraint`]s, `Length(n)`, `Min(n)`, `Max(n)`, `Fill(n)`,
//! `Percentage(n)` or `Ratio(a, b)`, or `Fit` for the child's preferred size
//! as [`Stack::fit`] measures it, at every render: it follows a label
//! whose text changes or wraps, and a `Slot` once it is filled. A child
//! with no size of its own, like a `List` or a `Panel` around one, takes
//! all the space when fitted; give that one a constraint. `alignment` is `Left`, `Center` or `Right`,
//! and `tone` one of the names of [`Tone`](crate::theme::Tone). `padding` is
//! the same number of cells on every side. `kind` and `size` take the names
//! of [`ButtonKind`] and [`ButtonSize`]. A menu's `items` are
//! `Item { id, label, hint }` and `Separator`; picking an item emits the
//! bar's [`triggered`](crate::components::ActionEventsSignalsExt::triggered)
//! with its `id`.
//!
//! What the program changes as it runs is not in the file: the items of a
//! list, the text typed into an input. Set those through the component.
//!
//! ## Your own components
//!
//! A `Slot` reserves a place for a component that only Rust can make, such
//! as one of your `#[eventful]` structs. The file decides where it goes, and
//! [`Screen::bind`] fills it:
//!
//! ```
//! use eventful_ratatui::{prelude::*, testing::Harness, ui::UiFile};
//!
//! let file = UiFile::from_source("app.ui.crod", r#"
//!     main: Screen {
//!         layout: Panel { title: "Workers", child: @workers },
//!         +workers: Slot,
//!     }
//! "#);
//! let screen = file.screen("main")?;
//! screen.bind("workers", Label::new("3 running"))?;
//! let ui = Harness::new(screen, 14, 3);
//! assert_eq!(ui.lines()[1], "│3 running   │");
//! # Ok::<(), eventful_ratatui::ui::UiError>(())
//! ```
//!
//! ## Reloading
//!
//! A screen in use can follow its file: [`Screen::reload`] applies an edited
//! file, [`Screen::watch`] does so whenever the file changes on disk, and
//! [`Screen::set_variants`] switches to another arrangement, when the
//! terminal gets narrow, say. What a reload keeps depends on whether a node
//! has a key:
//!
//! - **A component with a key keeps its instance** while its key and kind
//!   stay: the handles Rust got from [`Screen::get`], the event connections
//!   to it, its focus and its state, such as typed text, a selection, or
//!   what a [`Slot`] was filled with. This holds for containers too, and
//!   when the component moves elsewhere in the tree.
//! - **Only what the file changed is set.** A field the edit left alone keeps
//!   its current value, also when the program or the user changed it since:
//!   a dragged divider stays where it is unless `ratio` itself was edited.
//! - **A node written in place is built anew** on every reload, as it has no
//!   key to find it by. That costs nothing for a wrapper or a static label;
//!   give a node a key if it has state worth keeping.
//! - A key whose node changed kind gets a new component, a new key is
//!   built, and a key that is gone is dropped. [`Reload`] lists them.
//!
//! A file that fails to load changes nothing: the screen stays as it was
//! and the error says why.
//!
//! ```no_run
//! use eventful_ratatui::{prelude::*, ui::UiFile};
//! use std::time::Duration;
//!
//! let screen = UiFile::open("ui/app.ui.crod")?
//!     .variants(["compact"])
//!     .screen("main")?;
//! // While developing: save the file and see the change.
//! screen.watch(Duration::from_millis(500));
//! // In the root component's `on_input`, on `InputEvent::Resize(width, _)`:
//! # let width = 80;
//! screen.set_variants(if width < 80 { vec!["compact"] } else { vec![] })?;
//! # Ok::<(), Box<dyn std::error::Error>>(())
//! ```
//!
//! ## Editor support
//!
//! A file that starts with `#![schema("crate:eventful-ratatui@0.1#ui")]` is
//! checked by `crol check` and the CROL language server, which also complete
//! node names, fields and the `@` keys of the screen.
mod format;

use crate::{
    Component,
    components::{
        Badge, Button, ButtonKind, ButtonSize, KeyHints, Label, List, LogView, MenuBar, Panel,
        ProgressBar, Split, Stack, Tabs, TextInput, handle,
    },
    invalidate, theme,
};
use crol::{CrolComposer, CrolConfig, CrolLayer, CrolVariants, IdOr};
use format::{Child, Node};
use ratatui::{
    layout::{Alignment, Constraint, Direction},
    widgets::Padding,
};
use ratatui_core::{
    buffer::Buffer,
    layout::{Rect, Size},
};
use std::{
    cell::RefCell,
    collections::{BTreeMap, BTreeSet},
    fmt, io,
    path::{Path, PathBuf},
    rc::Rc,
    time::{Duration, Instant, SystemTime},
};

/// The key of a screen's root node.
const LAYOUT: &str = "layout";

/// A UI file: screens laid out in a [CROL](https://crates.io/crates/crol)
/// data file (`.crod`). See [the module docs](self) for the format.
///
/// Getting a file only reads its text; [`screen`](Self::screen) evaluates it
/// and builds the components of one screen.
///
/// ```
/// use eventful_ratatui::{prelude::*, testing::Harness, ui::UiFile};
///
/// let file = UiFile::from_source("hello.ui.crod", r#"
///     hello: Screen { layout: Label { text: "Hello" } }
/// "#);
/// let ui = Harness::new(file.screen("hello")?, 10, 1);
/// assert_eq!(ui.lines(), ["Hello"]);
/// # Ok::<(), eventful_ratatui::ui::UiError>(())
/// ```
#[derive(Clone, Debug)]
pub struct UiFile {
    /// Where the source came from, for messages.
    name: String,
    /// The file it was read from, if any: what `Screen::watch` checks.
    path: Option<PathBuf>,
    source: String,
    variants: Vec<String>,
}

impl UiFile {
    /// Read the UI file at `path`. The path names it in error messages. The
    /// contents are not checked until [`screen`](Self::screen).
    ///
    /// ```no_run
    /// use eventful_ratatui::ui::UiFile;
    ///
    /// let file = UiFile::open("ui/dashboard.ui.crod")?;
    /// # Ok::<(), std::io::Error>(())
    /// ```
    ///
    /// # Errors
    /// Returns the I/O error if the file cannot be read or is not UTF-8.
    pub fn open(path: impl AsRef<Path>) -> io::Result<Self> {
        let path = path.as_ref();
        Ok(Self {
            path: Some(path.to_owned()),
            ..Self::from_source(path.display().to_string(), std::fs::read_to_string(path)?)
        })
    }

    /// A UI file from its text; `name` names it in error messages. For files
    /// embedded with `include_str!`. See [`UiFile`] for an example.
    pub fn from_source(name: impl Into<String>, source: impl Into<String>) -> Self {
        Self {
            name: name.into(),
            path: None,
            source: source.into(),
            variants: Vec::new(),
        }
    }

    /// Declare the variants the file may use: `<compact> { ... }` in the file
    /// applies when [`screen_with`](Self::screen_with) is given `"compact"`.
    /// Each is a flag of its own, so any number can be picked together. This
    /// replaces the variants declared before.
    ///
    /// See [the module docs](self#the-format) for an example.
    #[must_use]
    pub fn variants<V: Into<String>>(mut self, variants: impl IntoIterator<Item = V>) -> Self {
        self.variants = variants.into_iter().map(Into::into).collect();
        self
    }

    /// The name given when the file was made: its path, or the name passed to
    /// [`from_source`](Self::from_source).
    ///
    /// ```
    /// use eventful_ratatui::ui::UiFile;
    ///
    /// assert_eq!(UiFile::from_source("app.ui.crod", "").name(), "app.ui.crod");
    /// ```
    pub fn name(&self) -> &str {
        &self.name
    }

    /// Build the screen under the root key `key`, with no variant picked.
    /// Each call builds new components, which share nothing with those of an
    /// earlier call.
    ///
    /// # Errors
    /// See [`screen_with`](Self::screen_with).
    pub fn screen(&self, key: &str) -> Result<Screen, UiError> {
        self.screen_with(key, [] as [&str; 0])
    }

    /// Build the screen under the root key `key` as the file describes it
    /// with `variants` picked. See [the module docs](self#the-format) for an
    /// example.
    ///
    /// # Errors
    /// Returns a [`UiError`] naming the file when:
    ///
    /// - the file is not valid CROL, or does not fit the format: an unknown
    ///   node or field, a missing field, a value of the wrong type;
    /// - an `@name` names nothing;
    /// - a variant in `variants` was not declared with
    ///   [`variants`](Self::variants);
    /// - there is no screen `key`, or it has no `layout`;
    /// - a child is an id that is not a key of its own screen (`@::name`,
    ///   `@other.name`), or is `@layout`;
    /// - a component is placed twice, or inside itself.
    pub fn screen_with<V: AsRef<str>>(
        &self,
        key: &str,
        variants: impl IntoIterator<Item = V>,
    ) -> Result<Screen, UiError> {
        let picked = variants
            .into_iter()
            .map(|variant| variant.as_ref().to_owned())
            .collect();
        Ok(Screen(Rc::new(ScreenState::new(key, self, picked)?)))
    }

    /// The nodes of the screen `key` with the variants `picked`, evaluated.
    fn nodes(&self, key: &str, picked: &[String]) -> Result<BTreeMap<String, Node>, UiError> {
        let fail = |err: crol::Error| UiError::new(&self.name, err);
        let declared = self
            .variants
            .iter()
            .fold(CrolVariants::new(), |all, variant| {
                all.add_discrete(variant.clone())
            });
        // Data mode: scopes and variants need layered data, so the file is
        // one layer. The schema tells the composer which values are scopes.
        // The error already names the file in full; inside it the file name
        // is enough to say where.
        let name = Path::new(&self.name)
            .file_name()
            .map_or(self.name.as_str().into(), |name| name.to_string_lossy());
        let document = format!("{}.crod", name.trim_end_matches(".crod"));
        let mut composer = CrolComposer::with_cfg(CrolConfig {
            variants: declared,
            strict_ids: true,
            ..Default::default()
        })
        .schema(crol::schema::build::<format::File>())
        .load_layer(CrolLayer::from_sources(
            "ui",
            [(document, self.source.clone())],
        ));
        for variant in picked {
            composer = composer.with_variant(variant.clone()).map_err(fail)?;
        }
        let data = composer.compose_data().map_err(fail)?;
        Ok(data.get::<format::Screen>(key).map_err(fail)?.0)
    }

    /// An error about the screen `key` of this file.
    fn fail(&self, key: &str, message: &str) -> UiError {
        UiError::new(&self.name, format!("screen `{key}`: {message}"))
    }
}

/// Why a [`UiFile`] could not be turned into a [`Screen`], or a screen has no
/// such component. The message names the file or the screen.
///
/// ```
/// use eventful_ratatui::ui::UiFile;
///
/// let file = UiFile::from_source("app.ui.crod", r#"
///     main: Screen { layout: Panel { child: @missing } }
/// "#);
/// let error = file.screen("main").unwrap_err();
/// assert!(error.to_string().starts_with("ui app.ui.crod: "));
/// assert!(error.to_string().contains("@missing"));
/// ```
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct UiError {
    message: String,
}

impl UiError {
    fn new(file: &str, message: impl fmt::Display) -> Self {
        Self {
            message: format!("ui {file}: {message}"),
        }
    }
}

impl fmt::Display for UiError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.message)
    }
}

impl std::error::Error for UiError {}

handle! {
    /// One screen of a [`UiFile`], built: a component that draws the screen's
    /// `layout`, and the way to its components by key.
    ///
    /// Render it like any component, as the root given to
    /// [`Tui::run`](crate::Tui::run) or inside one of your own. Cloning
    /// gives another handle to the same screen.
    ///
    /// ```
    /// use eventful_ratatui::{prelude::*, testing::Harness, ui::UiFile};
    ///
    /// let file = UiFile::from_source("app.ui.crod", r#"
    ///     main: Screen {
    ///         layout: Stack {
    ///             direction: Vertical,
    ///             children: [(Length(1), @status), (Fill(1), @items)],
    ///         },
    ///         +status: Badge { text: "idle", tone: Info },
    ///         +items: List { vim_keys: true },
    ///     }
    /// "#);
    /// let screen = file.screen("main")?;
    /// let items: List = screen.get("items")?;
    /// items.set_items(["one", "two"]);
    /// screen.get::<Badge>("status")?.set_text("ready");
    ///
    /// let ui = Harness::new(screen, 12, 3);
    /// assert!(ui.lines()[0].contains("ready"));
    /// assert!(ui.lines()[2].contains("two"));
    /// # Ok::<(), eventful_ratatui::ui::UiError>(())
    /// ```
    ///
    /// The screen itself takes no focus and handles no input; its components
    /// do, in the order the layout renders them.
    ///
    /// A screen follows its file: [`reload`](Self::reload) applies an edited
    /// file to the components there are, [`watch`](Self::watch) does so
    /// whenever the file changes on disk, and
    /// [`set_variants`](Self::set_variants) switches arrangement. See [the
    /// module docs](self#reloading) for what a reload keeps.
    Screen(ScreenState)
}

#[doc(hidden)]
pub struct ScreenState {
    key: String,
    inner: RefCell<Inner>,
    watch: RefCell<Option<Watch>>,
    /// Why the last reload by `watch` failed, if it did.
    error: RefCell<Option<UiError>>,
}

/// What a reload replaces.
struct Inner {
    /// The file the screen was last built from, and the variants picked.
    file: UiFile,
    picked: Vec<String>,
    /// The nodes as last loaded: what the file said, to tell an edit from a
    /// change made by the program or the user.
    nodes: BTreeMap<String, Node>,
    entries: BTreeMap<String, Entry>,
    root: Rc<dyn Component>,
    unplaced: Vec<String>,
}

/// A file checked for changes while the screen renders.
struct Watch {
    every: Duration,
    checked: Instant,
    /// The modification time of the version the screen shows; `None` when
    /// it could not be read, or the last version failed to load: the next
    /// check then tries again, as a file caught half written may be whole
    /// by then without a later time.
    modified: Option<SystemTime>,
    /// What the reloads since the last `take_watch_reload` did.
    reload: Reload,
}

/// What a reload did to the keys of a [`Screen`].
///
/// Handles from [`Screen::get`] to the keys in `removed` and `replaced` no
/// longer belong to the screen: get the replaced ones again, and connect
/// their events again. Every other key kept its component.
///
/// ```
/// use eventful_ratatui::{prelude::*, ui::UiFile};
///
/// let file = |body: &str| UiFile::from_source("app.ui.crod", format!("main: Screen {{ {body} }}"));
/// let screen = file(r#"
///     layout: Panel { child: @a },
///     +a: Label { text: "a" },
///     +b: Label { text: "b" },
/// "#).screen("main")?;
///
/// let reload = screen.reload(&file(r#"
///     layout: Panel { child: @a },
///     +a: Badge { text: "a" },
///     +c: Label { text: "c" },
/// "#))?;
/// assert_eq!(reload.replaced, ["a"]);
/// assert_eq!(reload.removed, ["b"]);
/// assert_eq!(reload.added, ["c"]);
/// # Ok::<(), eventful_ratatui::ui::UiError>(())
/// ```
#[derive(Clone, Debug, Default, PartialEq, Eq)]
#[non_exhaustive]
pub struct Reload {
    /// Keys the screen did not have before, in alphabetical order.
    pub added: Vec<String>,
    /// Keys the screen no longer has, in alphabetical order. Their
    /// components are dropped once the last handle to them is.
    pub removed: Vec<String>,
    /// Keys whose node changed kind, such as a `Label` that became a
    /// `Badge`, in alphabetical order: each has a new component.
    pub replaced: Vec<String>,
}

impl Reload {
    /// Add what a later reload did.
    fn merge(&mut self, later: Reload) {
        for (all, new) in [
            (&mut self.added, later.added),
            (&mut self.removed, later.removed),
            (&mut self.replaced, later.replaced),
        ] {
            all.extend(new);
            all.sort();
            all.dedup();
        }
    }
}

impl Screen {
    /// The screen's key in its file.
    ///
    /// ```
    /// use eventful_ratatui::ui::UiFile;
    ///
    /// let file = UiFile::from_source("app.ui.crod", "main: Screen { layout: Slot }");
    /// assert_eq!(file.screen("main")?.key(), "main");
    /// # Ok::<(), eventful_ratatui::ui::UiError>(())
    /// ```
    pub fn key(&self) -> &str {
        &self.0.key
    }

    /// The component under `key`, as a handle to the one the screen draws.
    /// `C` is the component type the file gives it: [`TextInput`] for
    /// `+name: TextInput { ... }`. The `layout` is a key like the others.
    /// See [`Screen`] for an example.
    ///
    /// # Errors
    /// Returns a [`UiError`] naming the screen if it has no such key, or the
    /// node under it is not a `C`:
    ///
    /// ```
    /// use eventful_ratatui::{prelude::*, ui::UiFile};
    ///
    /// let file = UiFile::from_source("app.ui.crod", r#"
    ///     main: Screen { layout: Panel { child: @name }, +name: TextInput {} }
    /// "#);
    /// let screen = file.screen("main")?;
    /// let error = screen.get::<List>("name").unwrap_err();
    /// assert_eq!(error.to_string(), "ui screen `main`: `name` is a TextInput, not a List");
    /// # Ok::<(), eventful_ratatui::ui::UiError>(())
    /// ```
    pub fn get<C: UiComponent>(&self, key: &str) -> Result<C, UiError> {
        let fail = |message: String| UiError {
            message: format!("ui screen `{}`: {message}", self.0.key),
        };
        let inner = self.0.inner.borrow();
        let entry = inner
            .entries
            .get(key)
            .ok_or_else(|| fail(format!("there is no component `{key}`")))?;
        C::from_entry(entry)
            .ok_or_else(|| fail(format!("`{key}` is a {}, not a {}", entry.kind(), C::KIND)))
    }

    /// Fill the `Slot` under `key` with `component`, and redraw. Shorthand
    /// for [`get`](Self::get) and [`Slot::set`]. See [the module
    /// docs](self#your-own-components) for an example.
    ///
    /// # Errors
    /// Returns a [`UiError`] if the screen has no such key or it is not a
    /// `Slot`.
    pub fn bind(&self, key: &str, component: impl Component + 'static) -> Result<(), UiError> {
        self.get::<Slot>(key)?.set(component);
        Ok(())
    }

    /// The keys of the screen's components, `layout` included, in
    /// alphabetical order.
    ///
    /// ```
    /// use eventful_ratatui::ui::UiFile;
    ///
    /// let file = UiFile::from_source("app.ui.crod", r#"
    ///     main: Screen { layout: Panel { child: @name }, +name: TextInput {} }
    /// "#);
    /// assert_eq!(file.screen("main")?.keys(), ["layout", "name"]);
    /// # Ok::<(), eventful_ratatui::ui::UiError>(())
    /// ```
    pub fn keys(&self) -> Vec<String> {
        self.0.inner.borrow().entries.keys().cloned().collect()
    }

    /// The keys of components that nothing places, in alphabetical order.
    /// They are built and [`get`](Self::get) returns them, but the screen
    /// does not draw them: usually a child left out of the layout by
    /// mistake, sometimes one that only another variant places.
    ///
    /// ```
    /// use eventful_ratatui::ui::UiFile;
    ///
    /// let file = UiFile::from_source("app.ui.crod", r#"
    ///     main: Screen {
    ///         layout: Panel { child: @name },
    ///         +name: TextInput {},
    ///         +forgotten: Label { text: "never shown" },
    ///     }
    /// "#);
    /// assert_eq!(file.screen("main")?.unplaced(), ["forgotten"]);
    /// # Ok::<(), eventful_ratatui::ui::UiError>(())
    /// ```
    pub fn unplaced(&self) -> Vec<String> {
        self.0.inner.borrow().unplaced.clone()
    }

    /// Make the screen what `file` describes, keeping the components there
    /// are, and redraw. The variants picked stay picked. See [the module
    /// docs](self#reloading) for what is kept, and [`Reload`] for what the
    /// result tells.
    ///
    /// ```
    /// use eventful_ratatui::{prelude::*, testing::Harness, ui::UiFile};
    ///
    /// let file = UiFile::from_source("app.ui.crod", r#"
    ///     main: Screen { layout: Panel { title: "Name", child: @name }, +name: TextInput {} }
    /// "#);
    /// let screen = file.screen("main")?;
    /// let name: TextInput = screen.get("name")?;
    /// let mut ui = Harness::new(screen.clone(), 16, 3);
    /// ui.key("tab").type_text("ada");
    ///
    /// // The file was edited: another title, and a placeholder.
    /// screen.reload(&UiFile::from_source("app.ui.crod", r#"
    ///     main: Screen {
    ///         layout: Panel { title: "Who", child: @name },
    ///         +name: TextInput { placeholder: "Name" },
    ///     }
    /// "#))?;
    /// ui.render();
    /// assert_eq!(ui.lines()[0], "╭ Who ─────────╮");
    /// // The input is the same one: its text and focus are still there.
    /// assert_eq!(name.text(), "ada");
    /// assert!(name.is_focused());
    /// # Ok::<(), eventful_ratatui::ui::UiError>(())
    /// ```
    ///
    /// # Errors
    /// Returns a [`UiError`] for what [`UiFile::screen_with`] returns one,
    /// and the screen stays as it was: a file that is being edited is often
    /// wrong for a moment.
    pub fn reload(&self, file: &UiFile) -> Result<Reload, UiError> {
        let picked = self.0.inner.borrow().picked.clone();
        self.0.apply(file, picked)
    }

    /// Pick other variants of the screen's file, and redraw: a `<compact>`
    /// arrangement when the terminal gets narrow, say. The components are
    /// kept as in a [`reload`](Self::reload).
    ///
    /// ```
    /// use eventful_ratatui::{prelude::*, testing::Harness, ui::UiFile};
    ///
    /// let file = UiFile::from_source("panes.ui.crod", r#"
    ///     panes: Screen {
    ///         layout: Split { direction: Horizontal, first: @left, second: @right },
    ///         +left: Label { text: "left" },
    ///         +right: Label { text: "right" },
    ///         <compact> { layout.direction: Vertical }
    ///     }
    /// "#)
    /// .variants(["compact"]);
    /// let screen = file.screen("panes")?;
    /// let mut ui = Harness::new(screen.clone(), 21, 3);
    /// assert_eq!(ui.lines()[0], "left      │right");
    ///
    /// screen.set_variants(["compact"])?;
    /// ui.render();
    /// assert_eq!(ui.lines(), ["left", "─────────────────────", "right"]);
    /// # Ok::<(), eventful_ratatui::ui::UiError>(())
    /// ```
    ///
    /// # Errors
    /// Returns a [`UiError`] as [`reload`](Self::reload) does, also for a
    /// variant the file did not declare; the screen stays as it was.
    pub fn set_variants<V: AsRef<str>>(
        &self,
        variants: impl IntoIterator<Item = V>,
    ) -> Result<Reload, UiError> {
        let file = self.0.inner.borrow().file.clone();
        let picked = variants
            .into_iter()
            .map(|variant| variant.as_ref().to_owned())
            .collect();
        self.0.apply(&file, picked)
    }

    /// Reload the screen whenever its file changes on disk, checking every
    /// `every` while the screen is drawn. For development: edit the file,
    /// save, and see the running program change.
    ///
    /// The check is the file's modification time, and it asks for a redraw
    /// every `every`, so pick something like half a second. A file that
    /// fails to load leaves the screen as it was; the reason is in
    /// [`watch_error`](Self::watch_error) until a later version loads.
    /// A screen whose file came from [`UiFile::from_source`] has no file to
    /// check, and this does nothing. A reload can replace components the
    /// program holds handles to; see
    /// [`take_watch_reload`](Self::take_watch_reload).
    ///
    /// ```no_run
    /// use eventful_ratatui::ui::UiFile;
    /// use std::time::Duration;
    ///
    /// let screen = UiFile::open("ui/app.ui.crod")?.screen("main")?;
    /// if cfg!(debug_assertions) {
    ///     screen.watch(Duration::from_millis(500));
    /// }
    /// # Ok::<(), Box<dyn std::error::Error>>(())
    /// ```
    pub fn watch(&self, every: Duration) {
        // The time of the file as it is now: what the screen was built
        // from, give or take the moment between reading and this.
        let Some(modified) = self.0.inner.borrow().file.path.as_deref().map(modified) else {
            return;
        };
        *self.0.watch.borrow_mut() = Some(Watch {
            every,
            checked: Instant::now(),
            modified,
            reload: Reload::default(),
        });
        invalidate::after(every);
    }

    /// What the reloads by [`watch`](Self::watch) did to the screen's keys
    /// since this was last called; `None` if no key was added, removed or
    /// replaced. A program that holds handles from [`get`](Self::get) and
    /// expects the kinds of nodes to be edited can look here, in its
    /// `render` say, and get the replaced ones again.
    ///
    /// ```no_run
    /// use eventful_ratatui::{prelude::*, ui::UiFile};
    /// use std::time::Duration;
    ///
    /// let screen = UiFile::open("ui/app.ui.crod")?.screen("main")?;
    /// let mut status: Badge = screen.get("status")?;
    /// screen.watch(Duration::from_millis(500));
    /// // Later, each frame:
    /// if let Some(reload) = screen.take_watch_reload()
    ///     && reload.replaced.iter().any(|key| key == "status")
    /// {
    ///     // An error if `status` is no badge any more.
    ///     status = screen.get("status")?;
    /// }
    /// # Ok::<(), Box<dyn std::error::Error>>(())
    /// ```
    pub fn take_watch_reload(&self) -> Option<Reload> {
        let mut watch = self.0.watch.borrow_mut();
        let reload = std::mem::take(&mut watch.as_mut()?.reload);
        (reload != Reload::default()).then_some(reload)
    }

    /// Why the last reload by [`watch`](Self::watch) failed; `None` when it
    /// worked, or nothing was reloaded yet. Show it somewhere while
    /// developing: the screen keeps its last good state meanwhile.
    pub fn watch_error(&self) -> Option<UiError> {
        self.0.error.borrow().clone()
    }
}

impl ScreenState {
    fn new(key: &str, file: &UiFile, picked: Vec<String>) -> Result<Self, UiError> {
        let nodes = file.nodes(key, &picked)?;
        let unplaced = check(&nodes).map_err(|message| file.fail(key, &message))?;
        let (none, empty) = (BTreeMap::new(), BTreeMap::new());
        let (entries, _) = Builder::run(&nodes, &none, &empty);
        Ok(Self {
            key: key.to_owned(),
            inner: RefCell::new(Inner {
                file: file.clone(),
                picked,
                root: entries[LAYOUT].component().into(),
                nodes,
                entries,
                unplaced,
            }),
            watch: RefCell::default(),
            error: RefCell::default(),
        })
    }

    /// Make the screen what `file` describes with `picked`, or leave it as
    /// it is and say why not.
    fn apply(&self, file: &UiFile, picked: Vec<String>) -> Result<Reload, UiError> {
        // Everything that can fail comes first, so that a file that does not
        // load changes nothing.
        let nodes = file.nodes(&self.key, &picked)?;
        let unplaced = check(&nodes).map_err(|message| file.fail(&self.key, &message))?;
        let (entries, mut reload) = {
            let inner = self.inner.borrow();
            let built = Builder::run(&nodes, &inner.nodes, &inner.entries);
            let gone = inner.nodes.keys().filter(|name| !nodes.contains_key(*name));
            (
                built.0,
                Reload {
                    removed: gone.cloned().collect(),
                    ..built.1
                },
            )
        };
        reload.added.sort();
        reload.replaced.sort();
        *self.inner.borrow_mut() = Inner {
            file: file.clone(),
            picked,
            root: entries[LAYOUT].component().into(),
            nodes,
            entries,
            unplaced,
        };
        invalidate::invalidate();
        Ok(reload)
    }

    /// Reload if the watched file changed since the last look.
    fn poll(&self) {
        let path = {
            let mut watch = self.watch.borrow_mut();
            let Some(watch) = watch.as_mut() else {
                return;
            };
            invalidate::after(watch.every);
            if watch.checked.elapsed() < watch.every {
                return;
            }
            watch.checked = Instant::now();
            let Some(path) = self.inner.borrow().file.path.clone() else {
                return;
            };
            // A file that is missing for a moment, as while an editor
            // replaces it, is not a change.
            let Some(modified) = modified(&path) else {
                return;
            };
            if watch.modified.replace(modified) == Some(modified) {
                return;
            }
            path
        };
        let (declared, picked) = {
            let inner = self.inner.borrow();
            (inner.file.variants.clone(), inner.picked.clone())
        };
        let result = UiFile::open(&path)
            .map_err(|err| UiError::new(&path.display().to_string(), err))
            .and_then(|file| self.apply(&file.variants(declared), picked));
        let mut watch = self.watch.borrow_mut();
        let watch = watch.as_mut().expect("checked above; nothing removes it");
        *self.error.borrow_mut() = match result {
            Ok(reload) => {
                watch.reload.merge(reload);
                None
            }
            Err(error) => {
                watch.modified = None;
                Some(error)
            }
        };
    }
}

/// When the file at `path` was last modified, if that can be told.
fn modified(path: &Path) -> Option<SystemTime> {
    std::fs::metadata(path)
        .and_then(|meta| meta.modified())
        .ok()
}

impl fmt::Debug for ScreenState {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("ScreenState")
            .field("key", &self.key)
            .field("entries", &self.inner.borrow().entries)
            .finish_non_exhaustive()
    }
}

impl Component for ScreenState {
    fn render(&self, area: Rect, buf: &mut Buffer) {
        self.poll();
        // Out of the cell: rendering may reach back into the screen.
        let root = self.inner.borrow().root.clone();
        root.render(area, buf);
    }
    fn preferred_size(&self, available: Size) -> Size {
        let root = self.inner.borrow().root.clone();
        root.preferred_size(available)
    }
}

handle! {
    /// A place in a [`Screen`] for a component that only Rust can make,
    /// written `Slot` in a UI file. It draws what it was filled with, in all
    /// of its area, and nothing while empty.
    ///
    /// ```
    /// use eventful_ratatui::{prelude::*, testing::Harness, ui::{Slot, UiFile}};
    ///
    /// let file = UiFile::from_source("app.ui.crod", r#"
    ///     main: Screen {
    ///         layout: Stack { direction: Vertical, children: [(Fill(1), @content)] },
    ///         +content: Slot,
    ///     }
    /// "#);
    /// let screen = file.screen("main")?;
    /// let slot: Slot = screen.get("content")?;
    /// assert!(!slot.is_filled());
    ///
    /// let mut ui = Harness::new(screen, 10, 1);
    /// assert_eq!(ui.lines(), [""]);
    /// slot.set(Label::new("custom"));
    /// assert_eq!(ui.render().lines(), ["custom"]);
    /// # Ok::<(), eventful_ratatui::ui::UiError>(())
    /// ```
    ///
    /// The slot takes no focus itself; what fills it may. Its preferred size
    /// is that of its content, and nothing while empty, so that a `Fit` slot
    /// takes no room until it is filled.
    Slot(SlotState)
}

#[doc(hidden)]
#[derive(Default)]
pub struct SlotState {
    content: RefCell<Option<Rc<dyn Component>>>,
}

impl Slot {
    fn new() -> Self {
        Self(Rc::default())
    }

    /// Show `component` in the slot, in place of what it held, and redraw.
    /// See [`Slot`] for an example.
    pub fn set(&self, component: impl Component + 'static) {
        *self.0.content.borrow_mut() = Some(Rc::new(component));
        invalidate::invalidate();
    }

    /// Empty the slot, and redraw.
    ///
    /// ```
    /// use eventful_ratatui::{prelude::*, ui::{Slot, UiFile}};
    ///
    /// let file = UiFile::from_source("app.ui.crod", "main: Screen { layout: Slot }");
    /// let slot: Slot = file.screen("main")?.get("layout")?;
    /// slot.set(Label::new("custom"));
    /// slot.clear();
    /// assert!(!slot.is_filled());
    /// # Ok::<(), eventful_ratatui::ui::UiError>(())
    /// ```
    pub fn clear(&self) {
        *self.0.content.borrow_mut() = None;
        invalidate::invalidate();
    }

    /// Whether the slot holds a component.
    pub fn is_filled(&self) -> bool {
        self.0.content.borrow().is_some()
    }
}

impl fmt::Debug for SlotState {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("SlotState")
            .field("filled", &self.content.borrow().is_some())
            .finish()
    }
}

impl SlotState {
    /// The content, out of the cell: rendering it may fill the slot again.
    fn content(&self) -> Option<Rc<dyn Component>> {
        self.content.borrow().clone()
    }
}

impl Component for SlotState {
    fn render(&self, area: Rect, buf: &mut Buffer) {
        if let Some(content) = self.content() {
            content.render(area, buf);
        }
    }
    fn preferred_size(&self, available: Size) -> Size {
        self.content()
            .map_or(Size::ZERO, |content| content.preferred_size(available))
    }
}

/// A component type a UI file can hold, which [`Screen::get`] can return.
///
/// These are [`Stack`], [`Split`], [`Panel`], [`Tabs`], [`TextInput`],
/// [`List`], [`Label`], [`Badge`], [`Button`], [`ProgressBar`], [`LogView`],
/// [`KeyHints`], [`MenuBar`] and [`Slot`]. The trait cannot be
/// implemented outside this crate; your own components go in a [`Slot`].
///
/// ```
/// use eventful_ratatui::{prelude::*, ui::{Screen, UiComponent, UiError}};
///
/// /// Every input of a form, by key.
/// fn inputs(screen: &Screen, keys: &[&str]) -> Result<Vec<TextInput>, UiError> {
///     keys.iter().map(|key| component(screen, key)).collect()
/// }
/// fn component<C: UiComponent>(screen: &Screen, key: &str) -> Result<C, UiError> {
///     screen.get(key)
/// }
/// ```
pub trait UiComponent: sealed::Sealed {}

mod sealed {
    /// What [`Screen::get`](super::Screen::get) needs of a component type.
    pub trait Sealed: Sized {
        /// The node's name in a UI file.
        const KIND: &'static str;
        /// The handle in `entry`, if it is of this type.
        fn from_entry(entry: &super::Entry) -> Option<Self>;
    }
}
use sealed::Sealed;

/// The node kinds, each as the built component, with the conversions
/// [`Screen::get`] needs.
macro_rules! entries {
    ($($kind:ident,)*) => {
        /// A built node: a handle to its component.
        #[derive(Clone, Debug)]
        #[doc(hidden)]
        pub enum Entry {
            $($kind($kind),)*
        }

        impl Entry {
            /// The node's name in a UI file.
            fn kind(&self) -> &'static str {
                match self {
                    $(Self::$kind(_) => stringify!($kind),)*
                }
            }

            /// Another handle to the component, to give to a container.
            fn component(&self) -> Box<dyn Component> {
                match self {
                    $(Self::$kind(component) => Box::new(component.clone()),)*
                }
            }
        }

        $(
            impl Sealed for $kind {
                const KIND: &'static str = stringify!($kind);
                fn from_entry(entry: &Entry) -> Option<Self> {
                    match entry {
                        Entry::$kind(component) => Some(component.clone()),
                        #[allow(unreachable_patterns, reason = "one kind would have no other")]
                        _ => None,
                    }
                }
            }
            impl UiComponent for $kind {}
        )*
    };
}

entries! {
    Stack,
    Split,
    Panel,
    Tabs,
    TextInput,
    List,
    Label,
    Badge,
    Button,
    ProgressBar,
    LogView,
    KeyHints,
    MenuBar,
    Slot,
}

/// The children a node places, in the order it draws them.
fn children(node: &Node) -> Vec<&Child> {
    match node {
        Node::Stack { children, .. } => children.iter().map(|(_, child)| child).collect(),
        Node::Split { first, second, .. } => vec![first, second],
        Node::Panel { child, .. } => child.iter().collect(),
        Node::Tabs { pages } => pages.iter().map(|page| &page.child).collect(),
        Node::TextInput { .. }
        | Node::List { .. }
        | Node::Label { .. }
        | Node::Badge { .. }
        | Node::Button { .. }
        | Node::ProgressBar { .. }
        | Node::LogView { .. }
        | Node::KeyHints { .. }
        | Node::MenuBar { .. }
        | Node::Slot => Vec::new(),
    }
}

/// Check that the nodes of a screen can be built: there is a layout, every
/// id names a component of the screen, and each is placed at most once and
/// not inside itself. Returns the keys that nothing places.
fn check(nodes: &BTreeMap<String, Node>) -> Result<Vec<String>, String> {
    /// The walk over the nodes, keyed ones once each.
    struct Check<'a> {
        nodes: &'a BTreeMap<String, Node>,
        placed: BTreeSet<&'a str>,
        done: BTreeSet<&'a str>,
        /// The keyed nodes being walked, outermost first.
        open: Vec<&'a str>,
    }

    impl<'a> Check<'a> {
        fn keyed(&mut self, name: &'a str) -> Result<(), String> {
            if self.done.insert(name) {
                self.open.push(name);
                self.node(&self.nodes[name])?;
                self.open.pop();
            }
            Ok(())
        }

        fn node(&mut self, node: &'a Node) -> Result<(), String> {
            for child in children(node) {
                let id = match child {
                    IdOr::Value(node) => {
                        self.node(node)?;
                        continue;
                    }
                    IdOr::Id(id) => id,
                };
                let name = id.name().ok_or_else(|| {
                    format!("`{id}`: a child names a key of its own screen, as `@name`")
                })?;
                if name == LAYOUT {
                    return Err(format!("`{id}`: the layout cannot be placed"));
                }
                // Strict ids make crol refuse an id that names nothing, but
                // `@name` also finds a root key when the screen has none:
                // another screen.
                let Some((name, _)) = self.nodes.get_key_value(name) else {
                    return Err(format!("`{id}`: there is no component `{name}`"));
                };
                if self.open.contains(&name.as_str()) {
                    return Err(format!("`{id}`: `{name}` is placed inside itself"));
                }
                if !self.placed.insert(name) {
                    return Err(format!(
                        "`{id}`: `{name}` is placed twice; a component has one place"
                    ));
                }
                self.keyed(name)?;
            }
            Ok(())
        }
    }

    if !nodes.contains_key(LAYOUT) {
        return Err("there is no `layout`".to_owned());
    }
    let mut check = Check {
        nodes,
        placed: BTreeSet::new(),
        done: BTreeSet::new(),
        open: Vec::new(),
    };
    for name in nodes.keys() {
        check.keyed(name)?;
    }
    Ok(nodes
        .keys()
        .filter(|name| *name != LAYOUT && !check.placed.contains(name.as_str()))
        .cloned()
        .collect())
}

/// Builds the components of a screen from nodes that passed [`check`],
/// keeping the components of the screen as it was where it can.
struct Builder<'a> {
    nodes: &'a BTreeMap<String, Node>,
    /// The nodes and components of the screen before, by key; empty when
    /// the screen is new.
    old_nodes: &'a BTreeMap<String, Node>,
    old: &'a BTreeMap<String, Entry>,
    /// The keyed nodes done so far.
    built: BTreeMap<String, Entry>,
    reload: Reload,
}

impl<'a> Builder<'a> {
    fn run(
        nodes: &'a BTreeMap<String, Node>,
        old_nodes: &'a BTreeMap<String, Node>,
        old: &'a BTreeMap<String, Entry>,
    ) -> (BTreeMap<String, Entry>, Reload) {
        let mut builder = Self {
            nodes,
            old_nodes,
            old,
            built: BTreeMap::new(),
            reload: Reload::default(),
        };
        // The layout first, so that what it reaches is built in the order it
        // is drawn; then what nothing reaches, so that `get` finds it too.
        for name in std::iter::once(LAYOUT).chain(nodes.keys().map(String::as_str)) {
            builder.keyed(name);
        }
        (builder.built, builder.reload)
    }

    /// The component under `name`, a key of the screen: the one the screen
    /// had, brought up to date, or a new one.
    fn keyed(&mut self, name: &str) -> Entry {
        if let Some(entry) = self.built.get(name) {
            return entry.clone();
        }
        let node = &self.nodes[name];
        let entry = match (self.old_nodes.get(name), self.old.get(name)) {
            (Some(was), Some(entry)) => {
                if self.update(entry, was, node) {
                    entry.clone()
                } else {
                    self.reload.replaced.push(name.to_owned());
                    self.node(node)
                }
            }
            _ => {
                self.reload.added.push(name.to_owned());
                self.node(node)
            }
        };
        self.built.insert(name.to_owned(), entry.clone());
        entry
    }

    /// The component for a child: the one a key names, or a new one for a
    /// node written in place.
    fn child(&mut self, child: &'a Child) -> Box<dyn Component> {
        match child {
            IdOr::Value(node) => self.node(node).component(),
            IdOr::Id(id) => {
                let name = id.name().expect("checked: a child is one key");
                self.keyed(name).component()
            }
        }
    }

    /// Give `stack` the children of a node, in place of those it has.
    fn stack_children(&mut self, stack: &Stack, children: &'a [(format::Size, Child)]) {
        stack.clear();
        for (size, child) in children {
            let child = self.child(child);
            match constraint(*size) {
                Some(constraint) => stack.push(constraint, child),
                None => stack.push_fit(child),
            }
        }
    }

    /// A new component for `node`.
    fn node(&mut self, node: &'a Node) -> Entry {
        match node {
            Node::Stack {
                direction,
                spacing,
                children,
            } => {
                let stack = match direction {
                    format::Direction::Vertical => Stack::vertical(),
                    format::Direction::Horizontal => Stack::horizontal(),
                }
                .spacing(*spacing);
                self.stack_children(&stack, children);
                Entry::Stack(stack)
            }
            Node::Split {
                direction,
                ratio,
                min,
                first,
                second,
            } => {
                let (first, second) = (self.child(first), self.child(second));
                let split = match direction {
                    format::Direction::Horizontal => Split::horizontal(first, second),
                    format::Direction::Vertical => Split::vertical(first, second),
                };
                Entry::Split(split.ratio(*ratio).min_size(*min))
            }
            Node::Panel {
                title,
                footer,
                padding,
                child,
            } => {
                let mut panel = Panel::new(title.clone())
                    .footer(footer.clone())
                    .padding(Padding::uniform(*padding));
                if let Some(child) = child {
                    panel = panel.child(self.child(child));
                }
                Entry::Panel(panel)
            }
            Node::Tabs { pages } => {
                let mut tabs = Tabs::new();
                for page in pages {
                    tabs = tabs.page(page.title.clone(), self.child(&page.child));
                }
                Entry::Tabs(tabs)
            }
            Node::TextInput {
                placeholder,
                password,
                max_chars,
            } => {
                let mut input = TextInput::new().placeholder(placeholder.clone());
                if *password {
                    input = input.password();
                }
                if let Some(max) = max_chars {
                    input = input.max_chars(*max);
                }
                Entry::TextInput(input)
            }
            Node::List {
                vim_keys,
                multi_select,
            } => {
                let mut list = List::new(Vec::<String>::new());
                if *vim_keys {
                    list = list.vim_keys();
                }
                if *multi_select {
                    list = list.multi_select();
                }
                Entry::List(list)
            }
            Node::Label {
                text,
                muted,
                wrap,
                alignment,
            } => {
                let mut label = Label::new(text.clone()).alignment(align(*alignment));
                if *muted {
                    label = label.muted();
                }
                if *wrap {
                    label = label.wrap();
                }
                Entry::Label(label)
            }
            Node::Badge { text, tone, solid } => {
                let badge = Badge::new(text.clone()).tone(tone_of(*tone));
                Entry::Badge(if *solid { badge.solid() } else { badge })
            }
            Node::Button { label, kind, size } => {
                let button = Button::new(label.clone());
                button.set_kind(kind_of(*kind));
                button.set_size(size_of(*size));
                Entry::Button(button)
            }
            Node::ProgressBar { label } => {
                let bar = ProgressBar::new();
                bar.set_label(label.clone());
                Entry::ProgressBar(bar)
            }
            Node::LogView { wrap, max_lines } => {
                let log = LogView::new().max_lines(*max_lines);
                Entry::LogView(if *wrap { log.wrap() } else { log })
            }
            Node::KeyHints { hints } => {
                let strip = KeyHints::new();
                strip.set_hints(hints.clone());
                Entry::KeyHints(strip)
            }
            Node::MenuBar { menus } => {
                let bar = MenuBar::new();
                fill(&bar, menus);
                Entry::MenuBar(bar)
            }
            Node::Slot => Entry::Slot(Slot::new()),
        }
    }

    /// Bring the component in `entry`, built from `was`, up to date with
    /// `node`. A field is set only where the file changed it, so that what
    /// the program or the user changed since stays: a dragged divider, a
    /// status text. Children are placed anew, as they may be new components.
    /// Returns `false`, having done nothing, if `node` is of another kind.
    fn update(&mut self, entry: &Entry, was: &Node, node: &'a Node) -> bool {
        /// Call `$set` with the new value of each field the file changed.
        macro_rules! changed {
            ($(($old:expr, $new:expr) => $set:expr;)*) => {{
                $(if $old != $new {
                    #[allow(clippy::redundant_closure_call, reason = "a setter per field")]
                    ($set)($new);
                })*
            }};
        }
        match (entry, was, node) {
            (
                Entry::Stack(stack),
                Node::Stack {
                    direction: old_direction,
                    spacing: old_spacing,
                    ..
                },
                Node::Stack {
                    direction,
                    spacing,
                    children,
                },
            ) => {
                changed! {
                    (old_direction, direction) => |d: &format::Direction| stack.set_direction(direct(*d));
                    (old_spacing, spacing) => |s: &u16| stack.set_spacing(*s);
                }
                self.stack_children(stack, children);
            }
            (
                Entry::Split(split),
                Node::Split {
                    direction: old_direction,
                    ratio: old_ratio,
                    min: old_min,
                    ..
                },
                Node::Split {
                    direction,
                    ratio,
                    min,
                    first,
                    second,
                },
            ) => {
                changed! {
                    (old_direction, direction) => |d: &format::Direction| split.set_direction(direct(*d));
                    (old_ratio, ratio) => |r: &f64| split.set_ratio(*r);
                    (old_min, min) => |m: &u16| split.set_min_size(*m);
                }
                split.set_first(self.child(first));
                split.set_second(self.child(second));
            }
            (
                Entry::Panel(panel),
                Node::Panel {
                    title: old_title,
                    footer: old_footer,
                    padding: old_padding,
                    ..
                },
                Node::Panel {
                    title,
                    footer,
                    padding,
                    child,
                },
            ) => {
                changed! {
                    (old_title, title) => |t: &String| panel.set_title(t.clone());
                    (old_footer, footer) => |f: &String| panel.set_footer(f.clone());
                    (old_padding, padding) => |p: &u16| panel.set_padding(Padding::uniform(*p));
                }
                match child {
                    Some(child) => panel.set_child(self.child(child)),
                    None => panel.clear_child(),
                }
            }
            (Entry::Tabs(tabs), Node::Tabs { .. }, Node::Tabs { pages }) => {
                // The selection follows its page: found by the key of what
                // it shows, or by its title when that is written in place.
                let Node::Tabs { pages: old_pages } = was else {
                    unreachable!("matched above");
                };
                let index = tabs.selection();
                let selected = old_pages.get(index).map(page_identity);
                tabs.clear();
                for page in pages {
                    tabs.push(page.title.clone(), self.child(&page.child));
                }
                let found = selected
                    .and_then(|was| pages.iter().position(|page| page_identity(page) == was));
                tabs.reselect(
                    found.unwrap_or(index),
                    found.is_some() || old_pages.is_empty(),
                );
            }
            (
                Entry::TextInput(input),
                Node::TextInput {
                    placeholder: old_placeholder,
                    password: old_password,
                    max_chars: old_max,
                },
                Node::TextInput {
                    placeholder,
                    password,
                    max_chars,
                },
            ) => changed! {
                (old_placeholder, placeholder) => |p: &String| input.set_placeholder(p.clone());
                (old_password, password) => |p: &bool| input.set_password(*p);
                (old_max, max_chars) => |m: &Option<usize>| input.set_max_chars(*m);
            },
            (
                Entry::List(list),
                Node::List {
                    vim_keys: old_vim,
                    multi_select: old_multi,
                },
                Node::List {
                    vim_keys,
                    multi_select,
                },
            ) => changed! {
                (old_vim, vim_keys) => |v: &bool| list.set_vim_keys(*v);
                (old_multi, multi_select) => |m: &bool| list.set_multi_select(*m);
            },
            (
                Entry::Label(label),
                Node::Label {
                    text: old_text,
                    muted: old_muted,
                    wrap: old_wrap,
                    alignment: old_alignment,
                },
                Node::Label {
                    text,
                    muted,
                    wrap,
                    alignment,
                },
            ) => changed! {
                (old_text, text) => |t: &String| label.set_text(t.clone());
                (old_muted, muted) => |m: &bool| label.set_muted(*m);
                (old_wrap, wrap) => |w: &bool| label.set_wrap(*w);
                (old_alignment, alignment) => |a: &format::Alignment| label.set_alignment(align(*a));
            },
            (
                Entry::Badge(badge),
                Node::Badge {
                    text: old_text,
                    tone: old_tone,
                    solid: old_solid,
                },
                Node::Badge { text, tone, solid },
            ) => changed! {
                (old_text, text) => |t: &String| badge.set_text(t.clone());
                (old_tone, tone) => |t: &format::Tone| badge.set_tone(tone_of(*t));
                (old_solid, solid) => |s: &bool| badge.set_solid(*s);
            },
            (
                Entry::Button(button),
                Node::Button {
                    label: old_label,
                    kind: old_kind,
                    size: old_size,
                },
                Node::Button { label, kind, size },
            ) => changed! {
                (old_label, label) => |l: &String| button.set_label(l.clone());
                (old_kind, kind) => |k: &format::ButtonKind| button.set_kind(kind_of(*k));
                (old_size, size) => |s: &format::ButtonSize| button.set_size(size_of(*s));
            },
            (
                Entry::ProgressBar(bar),
                Node::ProgressBar { label: old_label },
                Node::ProgressBar { label },
            ) => changed! {
                (old_label, label) => |l: &Option<String>| bar.set_label(l.clone());
            },
            (
                Entry::LogView(log),
                Node::LogView {
                    wrap: old_wrap,
                    max_lines: old_max,
                },
                Node::LogView { wrap, max_lines },
            ) => changed! {
                (old_wrap, wrap) => |w: &bool| log.set_wrap(*w);
                (old_max, max_lines) => |m: &usize| log.set_max_lines(*m);
            },
            (
                Entry::KeyHints(strip),
                Node::KeyHints { hints: old_hints },
                Node::KeyHints { hints },
            ) => changed! {
                (old_hints, hints) => |h: &Vec<(String, String)>| strip.set_hints(h.clone());
            },
            // Only when edited: filling the bar again enables every item.
            (Entry::MenuBar(bar), Node::MenuBar { menus: old_menus }, Node::MenuBar { menus }) => {
                changed! {
                    (old_menus, menus) => |m: &Vec<format::Menu>| {
                        bar.clear();
                        fill(bar, m);
                    };
                }
            }
            // What fills a slot is the program's.
            (Entry::Slot(_), Node::Slot, Node::Slot) => {}
            _ => return false,
        }
        true
    }
}

/// What makes a page the same one after an edit: the key of the component
/// it shows, or its title when its content is written in place.
fn page_identity(page: &format::Page) -> (Option<&str>, &str) {
    match &page.child {
        IdOr::Id(id) => (id.name(), ""),
        IdOr::Value(_) => (None, &page.title),
    }
}

/// Add the menus of a node to an empty bar.
fn fill(bar: &MenuBar, menus: &[format::Menu]) {
    // The builder methods work on a clone: it is a handle to the same bar.
    let mut bar = bar.clone();
    for menu in menus {
        bar = bar.menu(menu.title.clone());
        for entry in &menu.items {
            bar = match entry {
                format::MenuEntry::Item { id, label, hint } => {
                    bar.item(id.clone(), label.clone(), hint.clone())
                }
                format::MenuEntry::Separator => bar.separator(),
            };
        }
    }
}

fn kind_of(kind: format::ButtonKind) -> ButtonKind {
    match kind {
        format::ButtonKind::Primary => ButtonKind::Primary,
        format::ButtonKind::Secondary => ButtonKind::Secondary,
        format::ButtonKind::Destructive => ButtonKind::Destructive,
        format::ButtonKind::Ghost => ButtonKind::Ghost,
    }
}

fn size_of(size: format::ButtonSize) -> ButtonSize {
    match size {
        format::ButtonSize::Small => ButtonSize::Small,
        format::ButtonSize::Large => ButtonSize::Large,
    }
}

fn direct(direction: format::Direction) -> Direction {
    match direction {
        format::Direction::Vertical => Direction::Vertical,
        format::Direction::Horizontal => Direction::Horizontal,
    }
}

fn align(alignment: format::Alignment) -> Alignment {
    match alignment {
        format::Alignment::Left => Alignment::Left,
        format::Alignment::Center => Alignment::Center,
        format::Alignment::Right => Alignment::Right,
    }
}

fn tone_of(tone: format::Tone) -> theme::Tone {
    match tone {
        format::Tone::Neutral => theme::Tone::Neutral,
        format::Tone::Primary => theme::Tone::Primary,
        format::Tone::Success => theme::Tone::Success,
        format::Tone::Warning => theme::Tone::Warning,
        format::Tone::Error => theme::Tone::Error,
        format::Tone::Info => theme::Tone::Info,
    }
}

/// The ratatui constraint for a size; `None` for `Fit`, which the stack
/// measures as it renders.
fn constraint(size: format::Size) -> Option<Constraint> {
    Some(match size {
        format::Size::Length(cells) => Constraint::Length(cells),
        format::Size::Min(cells) => Constraint::Min(cells),
        format::Size::Max(cells) => Constraint::Max(cells),
        format::Size::Fill(share) => Constraint::Fill(share),
        format::Size::Percentage(percent) => Constraint::Percentage(percent),
        format::Size::Ratio(numerator, denominator) => Constraint::Ratio(numerator, denominator),
        format::Size::Fit => return None,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::testing::Harness;

    fn error(source: &str) -> String {
        UiFile::from_source("t.ui.crod", source)
            .screen("main")
            .unwrap_err()
            .to_string()
    }

    /// The schema tools like `crol check` and the language server use for UI
    /// files. Fails when it is out of date; `CROL_UPDATE_SCHEMA=1 cargo test
    /// --all-features` updates it.
    #[test]
    fn the_schema_file_is_up_to_date() {
        crol::schema::check_file::<format::File>("schemas/ui.schema.crol").unwrap();
    }

    /// A file using every node passes the schema as `crol check` and the
    /// language server see it, with and without its variant.
    #[test]
    fn a_file_with_every_node_passes_the_schema() {
        let source = r#"
            #![schema("crate:eventful-ratatui@0.1#ui")]
            pane := { padding: 1 },
            main: Screen {
                layout: Split { direction: Horizontal, ratio: 0.3, min: 10, first: @side, second: @pages },
                +side: Panel {
                    title: "Side",
                    footer: "1/2",
                    ..&pane,
                    child: Stack {
                        direction: Vertical,
                        spacing: 1,
                        children: [
                            (Length(1), @filter),
                            (Fill(1), @items),
                            (Fit, Label { text: "hint", muted: true, wrap: true, alignment: Center }),
                            (Ratio(1, 4), Badge { text: "idle", tone: Info, solid: true }),
                            (Length(1), Button { label: "Go", kind: Primary, size: Small }),
                            (Length(2), ProgressBar { label: "Importing" }),
                            (Min(3), LogView { wrap: true, max_lines: 100 }),
                            (Length(1), KeyHints { hints: [("q", "quit")] }),
                            (Length(1), MenuBar { menus: [Menu { title: "File", items: [
                                Item { id: "open", label: "Open", hint: "o" },
                                Separator,
                                Item { id: "quit", label: "Quit" },
                            ] }] }),
                        ],
                    },
                },
                +filter: TextInput { placeholder: "Filter", password: false, max_chars: 20 },
                +items: List { vim_keys: true, multi_select: true },
                +pages: Tabs { pages: [Page { title: "Custom", child: @custom }] },
                +custom: Slot,
                <compact> { layout.direction: Vertical, side.padding: 0 }
            }
        "#;
        let schema = crol::schema::build::<format::File>();
        for variant in [None, Some("compact")] {
            let mut composer = CrolComposer::with_cfg(CrolConfig {
                variants: CrolVariants::new().add_discrete("compact"),
                strict_ids: true,
                ..Default::default()
            })
            .schema(schema.clone())
            .load_layer(CrolLayer::from_sources(
                "ui",
                [("t.ui.crod".to_owned(), source.to_owned())],
            ));
            if let Some(variant) = variant {
                composer = composer.with_variant(variant).unwrap();
            }
            let data = composer.compose_data().unwrap();
            assert_eq!(data.warnings(), Vec::<String>::new(), "{variant:?}");
            let diagnostics = crol::check(&data, &schema, None, &Default::default());
            let messages: Vec<_> = diagnostics.into_iter().map(|d| d.message).collect();
            assert_eq!(messages, Vec::<String>::new(), "{variant:?}");
        }
        let file = UiFile::from_source("t.ui.crod", source).variants(["compact"]);
        let screen = file.screen_with("main", ["compact"]).unwrap();
        assert!(screen.unplaced().is_empty());
        assert_eq!(screen.keys().len(), 6);
    }

    #[test]
    fn ids_name_the_components_of_their_own_screen() {
        let file = UiFile::from_source(
            "t.ui.crod",
            r#"
            one: Screen { layout: Panel { child: @text }, +text: Label { text: "first" } }
            two: Screen { layout: Panel { child: @text }, +text: Label { text: "second" } }
            "#,
        );
        let one = Harness::new(file.screen("one").unwrap(), 10, 3);
        assert_eq!(one.lines()[1], "│first   │");
        let two = Harness::new(file.screen("two").unwrap(), 10, 3);
        assert_eq!(two.lines()[1], "│second  │");
    }

    #[test]
    fn nodes_in_place_nest_and_hold_ids() {
        let file = UiFile::from_source(
            "t.ui.crod",
            r#"
            main: Screen {
                layout: Stack {
                    direction: Vertical,
                    children: [
                        (Length(1), Stack {
                            direction: Horizontal,
                            spacing: 1,
                            children: [(Length(2), Label { text: "a:" }), (Fill(1), @name)],
                        }),
                        (Fit, Label { text: "two\nrows" }),
                        (Fill(1), Label { text: "rest", alignment: Right }),
                    ],
                },
                +name: TextInput { placeholder: "Name" },
            }
            "#,
        );
        let screen = file.screen("main").unwrap();
        assert!(screen.unplaced().is_empty());
        let ui = Harness::new(screen, 12, 4);
        assert_eq!(ui.lines(), ["a:  Name", "two", "rows", "        rest"]);
    }

    #[test]
    fn templates_and_variants_apply() {
        let file = UiFile::from_source(
            "t.ui.crod",
            r#"
            pane := { padding: 1 },
            main: Screen {
                layout: Panel { title: "T", ..&pane, child: @text },
                +text: Label { text: "x" },
                <compact> { layout.padding: 0 }
            }
            "#,
        )
        .variants(["compact"]);
        let padded = Harness::new(file.screen("main").unwrap(), 7, 5);
        assert_eq!(padded.lines()[2], "│ x   │");
        let compact = Harness::new(file.screen_with("main", ["compact"]).unwrap(), 7, 3);
        assert_eq!(compact.lines()[1], "│x    │");
        let undeclared = file.screen_with("main", ["wide"]).unwrap_err();
        assert!(undeclared.to_string().contains("`wide`"), "{undeclared}");
    }

    #[test]
    fn tabs_and_splits_place_their_children() {
        let file = UiFile::from_source(
            "t.ui.crod",
            r#"
            main: Screen {
                layout: Split { direction: Horizontal, ratio: 0.25, first: @side, second: @pages },
                +side: Label { text: "side" },
                +pages: Tabs { pages: [
                    Page { title: "One", child: Label { text: "first" } },
                    Page { title: "Two", child: @list },
                ] },
                +list: List { vim_keys: true },
            }
            "#,
        );
        let screen = file.screen("main").unwrap();
        let split: Split = screen.get("layout").unwrap();
        assert!((split.get_ratio() - 0.25).abs() < f64::EPSILON);
        let tabs: Tabs = screen.get("pages").unwrap();
        assert_eq!(tabs.titles(), ["One", "Two"]);
        screen.get::<List>("list").unwrap().set_items(["only item"]);
        let mut ui = Harness::new(screen, 30, 4);
        assert!(ui.text().contains("first"), "{}", ui.text());
        tabs.set_selection(1);
        assert!(ui.render().text().contains("only item"), "{}", ui.text());
    }

    fn screen_of(body: &str) -> UiFile {
        UiFile::from_source("t.ui.crod", format!("main: Screen {{ {body} }}")).variants(["compact"])
    }

    #[test]
    fn a_reload_keeps_components_and_what_changed_at_runtime() {
        let before = screen_of(
            r#"
            layout: Split { direction: Horizontal, ratio: 0.5, first: @pages, second: @side },
            +pages: Tabs { pages: [
                Page { title: "One", child: @name },
                Page { title: "Two", child: @status },
            ] },
            +name: TextInput {},
            +status: Badge { text: "idle" },
            +side: Slot,
            "#,
        );
        let screen = before.screen("main").unwrap();
        let split: Split = screen.get("layout").unwrap();
        let tabs: Tabs = screen.get("pages").unwrap();
        let name: TextInput = screen.get("name").unwrap();
        let status: Badge = screen.get("status").unwrap();
        screen.bind("side", Label::new("custom")).unwrap();
        let mut ui = Harness::new(screen.clone(), 41, 4);
        ui.click(2, 1).type_text("ada");
        assert!(name.is_focused());
        split.set_ratio(0.75);
        status.set_text("running");
        tabs.set_selection(1);
        ui.render();

        // An edit that touches none of that: a title and a placeholder.
        let edited = screen_of(
            r#"
            layout: Split { direction: Horizontal, ratio: 0.5, first: @pages, second: @side },
            +pages: Tabs { pages: [
                Page { title: "First", child: @name },
                Page { title: "Two", child: @status },
            ] },
            +name: TextInput { placeholder: "Name" },
            +status: Badge { text: "idle" },
            +side: Slot,
            "#,
        );
        assert_eq!(screen.reload(&edited).unwrap(), Reload::default());
        ui.render();
        assert_eq!(tabs.titles(), ["First", "Two"]);
        assert_eq!(tabs.selection(), 1);
        assert_eq!(name.text(), "ada");
        assert!((split.get_ratio() - 0.75).abs() < f64::EPSILON);
        assert!(ui.text().contains("running"), "{}", ui.text());
        assert!(ui.text().contains("custom"), "{}", ui.text());
        // The handles are those of the screen still.
        tabs.set_selection(0);
        assert!(ui.render().text().contains("ada"), "{}", ui.text());

        // An edit of what the program changed wins over it.
        let moved = screen_of(
            r#"
            layout: Split { direction: Horizontal, ratio: 0.25, first: @pages, second: @side },
            +pages: Tabs { pages: [Page { title: "Only", child: @name }] },
            +name: TextInput { placeholder: "Name" },
            +status: Badge { text: "done" },
            +side: Slot,
            "#,
        );
        screen.reload(&moved).unwrap();
        assert!((split.get_ratio() - 0.25).abs() < f64::EPSILON);
        assert_eq!(screen.unplaced(), ["status"]);
        assert_eq!(Harness::new(status, 10, 1).lines(), ["▐ done ▌"]);
    }

    #[test]
    fn a_reload_moves_components_and_rebuilds_nodes_in_place() {
        let screen = screen_of(
            r#"
            layout: Stack { direction: Vertical, children: [
                (Length(1), Label { text: "top" }),
                (Length(1), @name),
            ] },
            +name: TextInput {},
            "#,
        )
        .screen("main")
        .unwrap();
        let name: TextInput = screen.get("name").unwrap();
        let mut ui = Harness::new(screen.clone(), 12, 5);
        ui.key("tab").type_text("ada");

        // The input moves into a new panel, written in place.
        let reload = screen
            .reload(&screen_of(
                r#"
                layout: Stack { direction: Vertical, children: [
                    (Length(1), Label { text: "above" }),
                    (Length(3), Panel { title: "In", child: @name }),
                    (Length(1), @hint),
                ] },
                +name: TextInput {},
                +hint: Label { text: "new" },
                "#,
            ))
            .unwrap();
        assert_eq!(reload.added, ["hint"]);
        ui.render();
        assert_eq!(
            ui.lines(),
            [
                "above",
                "╭ In ──────╮",
                "│ ada      │",
                "╰──────────╯",
                "new"
            ]
        );
        assert!(name.is_focused());
        ui.type_text("!");
        assert_eq!(name.text(), "ada!");
    }

    #[test]
    fn the_other_components_build_and_reload() {
        let body = |hint: &str, menu: &str, kind: &str| {
            screen_of(&format!(
                r#"
                layout: Stack {{ direction: Vertical, children: [
                    (Length(1), @menu),
                    (Length(1), @go),
                    (Length(1), @progress),
                    (Fill(1), @log),
                    (Length(1), @hints),
                ] }},
                +menu: MenuBar {{ menus: [
                    Menu {{ title: "{menu}", items: [
                        Item {{ id: "open", label: "Open", hint: "o" }},
                        Separator,
                        Item {{ id: "quit", label: "Quit" }},
                    ] }},
                ] }},
                +go: Button {{ label: "Go", kind: {kind} }},
                +progress: ProgressBar {{}},
                +log: LogView {{ max_lines: 2 }},
                +hints: KeyHints {{ hints: [("q", "{hint}")] }},
                "#
            ))
        };
        let screen = body("quit", "File", "Primary").screen("main").unwrap();
        let menu: MenuBar = screen.get("menu").unwrap();
        let log: LogView = screen.get("log").unwrap();
        for line in ["one", "two", "three"] {
            log.push(line);
        }
        screen
            .get::<ProgressBar>("progress")
            .unwrap()
            .set_value(Some(1.0));
        let mut ui = Harness::new(screen.clone(), 20, 6);
        assert_eq!(
            ui.lines(),
            [
                " File",
                "  Go",
                "███████████████ 100%",
                "two",
                "three",
                " q  quit"
            ]
        );
        // The color of the first item's label while its menu is open.
        fn open_item(ui: &mut Harness<Screen>, menu: &MenuBar) -> ratatui::style::Color {
            menu.focus();
            ui.render().key("enter");
            let lines = ui.lines();
            let (y, x) = lines
                .iter()
                .enumerate()
                .find_map(|(y, line)| Some((y, line.find("Open")?)))
                .expect("the menu is open");
            let x = lines[y][..x].chars().count();
            let color = ui.buffer()[(x as u16, y as u16)].fg;
            ui.key("esc");
            color
        }
        let enabled = open_item(&mut ui, &menu);
        // Disabled by the program: an edit elsewhere leaves it so.
        menu.set_enabled("open", false);
        screen.reload(&body("leave", "File", "Ghost")).unwrap();
        ui.render();
        assert_ne!(open_item(&mut ui, &menu), enabled);
        assert_eq!(ui.lines()[5], " q  leave");
        assert_eq!(log.len(), 2);
        // An edit of the menus fills the bar again, items enabled.
        screen.reload(&body("leave", "Game", "Ghost")).unwrap();
        assert_eq!(ui.render().lines()[0], " Game");
        assert_eq!(open_item(&mut ui, &menu), enabled);
    }

    #[test]
    fn a_reload_keeps_the_selected_page() {
        let tabs_of = |pages: &str| {
            screen_of(&format!(
                r#"
                layout: Tabs {{ pages: [{pages}] }},
                +one: Label {{ text: "1" }},
                +two: TextInput {{}},
                +zero: Label {{ text: "0" }},
                "#
            ))
        };
        let one = r#"Page { title: "One", child: @one },"#;
        let two = r#"Page { title: "Two", child: @two },"#;
        let zero = r#"Page { title: "Zero", child: @zero },"#;
        let note = r#"Page { title: "Note", child: Label { text: "n" } },"#;
        let screen = tabs_of(&format!("{one}{two}{note}"))
            .screen("main")
            .unwrap();
        let tabs: Tabs = screen.get("layout").unwrap();
        let input: TextInput = screen.get("two").unwrap();
        let mut ui = Harness::new(screen.clone(), 40, 3);
        tabs.set_selection(1);
        input.focus();
        ui.render().type_text("x");

        // A page before it, and a new title: still the same page, by the
        // key of what it shows, and the input keeps focus.
        let renamed = r#"Page { title: "Second", child: @two },"#;
        screen
            .reload(&tabs_of(&format!("{zero}{one}{renamed}{note}")))
            .unwrap();
        ui.render();
        assert_eq!(tabs.selection(), 2);
        assert!(input.is_focused());
        ui.type_text("y");
        assert_eq!(input.text(), "xy");

        // The page is gone: focus leaves the input, which is not drawn.
        screen
            .reload(&tabs_of(&format!("{zero}{one}{note}")))
            .unwrap();
        ui.render();
        assert_eq!(tabs.selection(), 2);
        assert!(!input.is_focused());
        assert!(tabs.is_focused());

        // A page written in place is found by its title.
        screen.reload(&tabs_of(&format!("{note}{zero}"))).unwrap();
        ui.render();
        assert_eq!(tabs.selection(), 0);

        // Fewer pages than the index: the last one, and it stays there
        // when pages are added again.
        tabs.set_selection(1);
        screen.reload(&tabs_of(one)).unwrap();
        ui.render();
        assert_eq!(tabs.selection(), 0);
        screen
            .reload(&tabs_of(&format!("{one}{two}{zero}")))
            .unwrap();
        ui.render();
        assert_eq!(tabs.selection(), 0);
    }

    #[test]
    fn fit_follows_what_the_program_fills_in() {
        let screen = screen_of(
            r#"
            layout: Stack { direction: Vertical, children: [
                (Fit, @toolbar),
                (Fit, @note),
                (Fill(1), Label { text: "body" }),
            ] },
            +toolbar: Slot,
            +note: Label { text: "one two three", wrap: true },
            "#,
        )
        .screen("main")
        .unwrap();
        let mut ui = Harness::new(screen.clone(), 13, 4);
        // The empty slot takes no room.
        assert_eq!(ui.lines(), ["one two three", "body", "", ""]);
        screen.bind("toolbar", Label::new("tools")).unwrap();
        assert_eq!(ui.render().lines(), ["tools", "one two three", "body", ""]);
        // Narrower, the note wraps; its new text is followed too.
        assert_eq!(
            ui.resize(9, 4).lines(),
            ["tools", "one two", "three", "body"]
        );
        screen.get::<Label>("note").unwrap().set_text("short");
        assert_eq!(ui.render().lines(), ["tools", "short", "body", ""]);
    }

    #[test]
    fn a_failed_reload_changes_nothing() {
        let good = screen_of(
            "layout: Panel { title: \"T\", child: @text }, +text: Label { text: \"x\" },",
        );
        let screen = good.screen("main").unwrap();
        let mut ui = Harness::new(screen.clone(), 7, 3);
        let before = ui.lines();
        for bad in [
            // Not CROL, not the format, and not buildable: the title is
            // valid in each, and must not be applied.
            "layout: Panel { title: \"New\", child: @text ",
            "layout: Panel { title: \"New\", child: @text }, +text: Lable { text: \"x\" },",
            "layout: Panel { title: \"New\", child: @text }, +text: Panel { child: @text },",
        ] {
            let error = screen.reload(&screen_of(bad)).unwrap_err();
            assert!(error.to_string().starts_with("ui t.ui.crod: "), "{error}");
            assert_eq!(ui.render().lines(), before, "{bad}");
        }
        assert!(screen.set_variants(["wide"]).is_err());
        assert_eq!(screen.keys(), ["layout", "text"]);
    }

    #[test]
    fn variants_switch_on_a_screen_in_use() {
        let screen = screen_of(
            r#"
            layout: Split { direction: Horizontal, first: @name, second: Label { text: "right" } },
            +name: TextInput {},
            <compact> { layout.direction: Vertical }
            "#,
        )
        .screen("main")
        .unwrap();
        let name: TextInput = screen.get("name").unwrap();
        let mut ui = Harness::new(screen.clone(), 21, 3);
        ui.key("tab").type_text("ada");
        assert_eq!(screen.set_variants(["compact"]).unwrap(), Reload::default());
        assert_eq!(ui.render().lines()[2], "right");
        assert_eq!(name.text(), "ada");
        // A later reload keeps the variant.
        screen
            .reload(&screen_of(
                r#"
                layout: Split { direction: Horizontal, first: @name, second: Label { text: "new" } },
                +name: TextInput {},
                <compact> { layout.direction: Vertical }
                "#,
            ))
            .unwrap();
        assert_eq!(ui.render().lines()[2], "new");
        screen.set_variants([] as [&str; 0]).unwrap();
        assert!(ui.render().lines()[0].ends_with("│new"), "{}", ui.text());
    }

    #[test]
    fn a_watched_file_reloads_when_it_changes() {
        let path = std::env::temp_dir().join(format!("eventful-ui-{}.ui.crod", std::process::id()));
        let mut stamp = SystemTime::now();
        let mut write = |body: &str| {
            std::fs::write(&path, format!("main: Screen {{ {body} }}")).unwrap();
            // File systems keep times too coarsely to tell two quick saves
            // apart.
            stamp += Duration::from_secs(5);
            let file = std::fs::File::options().write(true).open(&path).unwrap();
            file.set_modified(stamp).unwrap();
        };
        write("layout: Panel { child: @text }, +text: Label { text: \"one\" },");
        let screen = UiFile::open(&path).unwrap().screen("main").unwrap();
        screen.watch(Duration::ZERO);
        let mut ui = Harness::new(screen.clone(), 9, 3);
        assert_eq!(ui.lines()[1], "│one    │");

        write("layout: Panel { child: @text }, +text: Label { text: \"two\" },");
        assert_eq!(ui.fire_timers().lines()[1], "│two    │");
        assert_eq!(screen.watch_error(), None);

        // A broken save keeps the screen, and says why.
        write("layout: Panel { child: @text }, +text: Label { text: ");
        assert_eq!(ui.fire_timers().lines()[1], "│two    │");
        let error = screen.watch_error().unwrap().to_string();
        assert!(error.contains(&path.display().to_string()), "{error}");

        write("layout: Panel { child: @text }, +text: Label { text: \"three\" },");
        assert_eq!(ui.fire_timers().lines()[1], "│three  │");
        assert_eq!(screen.watch_error(), None);
        assert_eq!(screen.take_watch_reload(), None);

        // A file caught half written, completed without a later time: the
        // failed version is tried again.
        let whole = "main: Screen { layout: Panel { child: @text }, +text: Badge { text: \"b\" } }";
        let stamp = std::fs::metadata(&path).unwrap().modified().unwrap() + Duration::from_secs(5);
        let save = |text: &str| {
            std::fs::write(&path, text).unwrap();
            let file = std::fs::File::options().write(true).open(&path).unwrap();
            file.set_modified(stamp).unwrap();
        };
        save(&whole[..40]);
        ui.fire_timers();
        assert!(screen.watch_error().is_some());
        save(whole);
        assert_eq!(ui.fire_timers().lines()[1], "│▐ b ▌  │");
        assert_eq!(screen.watch_error(), None);
        // The label became a badge: the program is told, once.
        let reload = screen.take_watch_reload().unwrap();
        assert_eq!(reload.replaced, ["text"]);
        assert_eq!(screen.take_watch_reload(), None);
        std::fs::remove_file(&path).unwrap();
    }

    #[test]
    fn watching_needs_a_file() {
        let screen = screen_of("layout: Slot,").screen("main").unwrap();
        screen.watch(Duration::ZERO);
        assert!(screen.0.watch.borrow().is_none());
        assert_eq!(screen.take_watch_reload(), None);
    }

    #[test]
    fn get_reports_missing_keys_and_wrong_types() {
        let file = UiFile::from_source(
            "t.ui.crod",
            "main: Screen {
                layout: Stack { direction: Vertical, children: [(Fill(1), @slot)] },
                +slot: Slot,
                +extra: Badge { text: \"b\" },
            }",
        );
        let screen = file.screen("main").unwrap();
        assert_eq!(screen.unplaced(), ["extra"]);
        assert_eq!(
            screen.get::<Slot>("nope").unwrap_err().to_string(),
            "ui screen `main`: there is no component `nope`"
        );
        assert_eq!(
            screen
                .bind("extra", Label::new("x"))
                .unwrap_err()
                .to_string(),
            "ui screen `main`: `extra` is a Badge, not a Slot"
        );
        screen.bind("slot", Label::new("bound")).unwrap();
        assert_eq!(Harness::new(screen, 8, 1).lines(), ["bound"]);
    }

    #[test]
    fn a_screen_needs_a_layout() {
        let message = error("main: Screen { +text: Label { text: \"x\" } }");
        assert_eq!(message, "ui t.ui.crod: screen `main`: there is no `layout`");
        let missing = UiFile::from_source("t.ui.crod", "other: Screen { layout: Slot }")
            .screen("main")
            .unwrap_err();
        assert!(missing.to_string().contains("`main`"), "{missing}");
    }

    #[test]
    fn a_component_has_one_place() {
        let twice = error(
            "main: Screen {
                layout: Split { direction: Vertical, first: @a, second: @a },
                +a: Slot,
            }",
        );
        assert!(
            twice.ends_with("`@a`: `a` is placed twice; a component has one place"),
            "{twice}"
        );
        let cycle = error(
            "main: Screen {
                layout: Panel { child: @a },
                +a: Panel { child: @b },
                +b: Panel { child: @a },
            }",
        );
        assert!(
            cycle.ends_with("`@a`: `a` is placed inside itself"),
            "{cycle}"
        );
        // Also where the layout does not reach.
        let unreached = error(
            "main: Screen { layout: Slot, +a: Panel { child: @b }, +b: Panel { child: @a } }",
        );
        assert!(unreached.contains("is placed inside itself"), "{unreached}");
        let layout = error("main: Screen { layout: Panel { child: @layout } }");
        assert!(
            layout.ends_with("`@layout`: the layout cannot be placed"),
            "{layout}"
        );
    }

    #[test]
    fn a_child_is_a_key_of_its_own_screen() {
        let other = "other: Screen { layout: Slot, +far: Slot }\n";
        let path = error(&format!(
            "{other}main: Screen {{ layout: Panel {{ child: @other.far }} }}"
        ));
        assert!(
            path.contains("a child names a key of its own screen"),
            "{path}"
        );
        // `@other` finds the root key, which is no component of `main`.
        let root = error(&format!(
            "{other}main: Screen {{ layout: Panel {{ child: @other }} }}"
        ));
        assert!(
            root.ends_with("`@other`: there is no component `other`"),
            "{root}"
        );
        let nothing = error("main: Screen { layout: Panel { child: @nope } }");
        assert!(nothing.contains("@nope"), "{nothing}");
    }

    #[test]
    fn format_errors_name_the_place() {
        let unknown = error("main: Screen { layout: Stak { direction: Vertical } }");
        assert!(
            unknown.contains("Stak") && unknown.contains("t.ui.crod:1"),
            "{unknown}"
        );
        let missing = error("main: Screen { layout: Label {} }");
        assert!(missing.contains("text"), "{missing}");
        // An id is no node: every entry of a screen is a component.
        let alias = error("main: Screen { layout: Slot, +a: Slot, +b: @a }");
        assert!(alias.contains("found an id"), "{alias}");
    }
}
