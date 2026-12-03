//! What a UI file deserializes into: the serde types behind
//! [`UiFile`](super::UiFile), and the source of the schema that `crol check`
//! and the CROL language server check UI files with. The doc comments here
//! are what the language server shows on hover.
use crol::{IdOr, Schema};
use serde::Deserialize;
use std::collections::BTreeMap;

/// A UI file: its screens by key.
pub(super) type File = BTreeMap<String, Screen>;

/// A child of a container: `@name` for a component of the same screen, or a
/// node written in place.
pub(super) type Child = IdOr<Box<Node>>;

/// A screen: a `layout` and the components it places, by key. It is a scope
/// for ids, so `@name` names a key of the screen it is written in.
#[derive(Deserialize, Schema)]
#[serde(transparent)]
#[crol(scope)]
pub(super) struct Screen(pub(super) BTreeMap<String, Node>);

/// A component or container of a screen.
#[derive(Deserialize, Schema)]
#[crol(explicit_defaults = false)]
pub(super) enum Node {
    /// Children in a row or column.
    Stack {
        /// `Vertical` for top to bottom, `Horizontal` for left to right.
        direction: Direction,
        /// Cells between children.
        #[serde(default)]
        spacing: u16,
        /// The children in order, each with its size along the direction.
        #[serde(default)]
        children: Vec<(Size, Child)>,
    },
    /// Two panes with a divider the user can drag.
    Split {
        /// `Horizontal` for side by side, `Vertical` for one above the other.
        direction: Direction,
        /// The first pane's share of the space, from 0 to 1.
        #[serde(default = "half")]
        ratio: f64,
        /// The fewest cells each pane keeps.
        #[serde(default = "three")]
        min: u16,
        /// The left or top pane.
        first: Child,
        /// The right or bottom pane.
        second: Child,
    },
    /// A bordered, titled container around one child.
    Panel {
        /// Text in the top border.
        #[serde(default)]
        title: String,
        /// Text in the bottom border.
        #[serde(default)]
        footer: String,
        /// Cells between the border and the child, on every side.
        #[serde(default)]
        padding: u16,
        /// What the panel shows.
        #[serde(default)]
        child: Option<Child>,
    },
    /// Pages behind a row of titles.
    Tabs {
        /// The pages in order; the first is selected.
        pages: Vec<Page>,
    },
    /// A one-line text field.
    TextInput {
        /// Text shown, dimmed, while the input is empty.
        #[serde(default)]
        placeholder: String,
        /// Show every character as a mask symbol.
        #[serde(default)]
        password: bool,
        /// The most characters the user can enter.
        #[serde(default)]
        max_chars: Option<usize>,
    },
    /// A list of rows with a selection. Its items come from the program.
    List {
        /// Also move with `j` and `k`, `g` and `G`.
        #[serde(default)]
        vim_keys: bool,
        /// Let the user mark several rows.
        #[serde(default)]
        multi_select: bool,
    },
    /// Text that takes no input.
    Label {
        /// The text; a newline starts a new row.
        text: String,
        /// Draw it in the theme's muted color.
        #[serde(default)]
        muted: bool,
        /// Wrap rows that do not fit the width.
        #[serde(default)]
        wrap: bool,
        /// Where each row sits in the label's width.
        #[serde(default)]
        alignment: Alignment,
    },
    /// A short status text in a tone's color.
    Badge {
        /// The text.
        text: String,
        /// The color role.
        #[serde(default)]
        tone: Tone,
        /// Fill the badge with the tone instead of tinting it.
        #[serde(default)]
        solid: bool,
    },
    /// A push button. What a click does is connected in the program.
    Button {
        /// The text on the button.
        label: String,
        /// How it is emphasized.
        #[serde(default)]
        kind: ButtonKind,
        /// How tall it is.
        #[serde(default)]
        size: ButtonSize,
    },
    /// A progress bar. Its value comes from the program.
    ProgressBar {
        /// Text above the bar.
        #[serde(default)]
        label: Option<String>,
    },
    /// A scrolling log. Its lines come from the program.
    LogView {
        /// Wrap long lines instead of cutting them off.
        #[serde(default)]
        wrap: bool,
        /// The most lines it keeps; the oldest are dropped.
        #[serde(default = "ten_thousand")]
        max_lines: usize,
    },
    /// A strip of key hints. It only shows them; the program binds the keys.
    KeyHints {
        /// The hints in order: the keys, then what they do.
        #[serde(default)]
        hints: Vec<(String, String)>,
    },
    /// A row of menus. Picking an item reports its `id` to the program.
    MenuBar {
        /// The menus, left to right.
        #[serde(default)]
        menus: Vec<Menu>,
    },
    /// A place the program fills with a component of its own.
    Slot,
}

fn ten_thousand() -> usize {
    10_000
}

/// A menu of a `MenuBar`.
#[derive(PartialEq, Eq, Deserialize, Schema)]
#[crol(explicit_defaults = false)]
pub(super) struct Menu {
    /// The title in the bar.
    pub(super) title: String,
    /// The rows of the menu, top to bottom.
    #[serde(default)]
    pub(super) items: Vec<MenuEntry>,
}

/// A row of a menu.
#[derive(PartialEq, Eq, Deserialize, Schema)]
#[crol(explicit_defaults = false)]
pub(super) enum MenuEntry {
    /// Something to pick.
    Item {
        /// What the program is told was picked.
        id: String,
        /// The text of the row.
        label: String,
        /// Text at the right, like the shortcut. It is only shown.
        #[serde(default)]
        hint: String,
    },
    /// A line between groups of items.
    Separator,
}

/// How a button is emphasized, from loudest to quietest.
#[derive(Clone, Copy, Default, PartialEq, Eq, Deserialize, Schema)]
pub(super) enum ButtonKind {
    /// The main action.
    Primary,
    /// An ordinary action.
    #[default]
    Secondary,
    /// A destructive action.
    Destructive,
    /// No fill until focused or hovered.
    Ghost,
}

/// How tall a button is.
#[derive(Clone, Copy, Default, PartialEq, Eq, Deserialize, Schema)]
pub(super) enum ButtonSize {
    /// One row.
    #[default]
    Small,
    /// Three rows.
    Large,
}

fn half() -> f64 {
    0.5
}

fn three() -> u16 {
    3
}

/// A page of `Tabs`.
#[derive(Deserialize, Schema)]
#[crol(explicit_defaults = false)]
pub(super) struct Page {
    /// The tab's title.
    pub(super) title: String,
    /// What the page shows while selected.
    pub(super) child: Child,
}

/// The way a container lays out its children.
#[derive(Clone, Copy, PartialEq, Eq, Deserialize, Schema)]
pub(super) enum Direction {
    /// Top to bottom.
    Vertical,
    /// Left to right.
    Horizontal,
}

/// The size of a child along its stack's direction, after ratatui's
/// constraints.
#[derive(Clone, Copy, PartialEq, Eq, Deserialize, Schema)]
pub(super) enum Size {
    /// Exactly this many cells.
    Length(u16),
    /// At least this many cells.
    Min(u16),
    /// At most this many cells.
    Max(u16),
    /// A share of the space that is left, in proportion to the other fills.
    Fill(u16),
    /// A percentage of the stack's size.
    Percentage(u16),
    /// A fraction of the stack's size: numerator, denominator.
    Ratio(u32, u32),
    /// The child's own preferred size, which follows the child as it changes.
    Fit,
}

/// Where a label's rows sit in its width.
#[derive(Clone, Copy, Default, PartialEq, Eq, Deserialize, Schema)]
pub(super) enum Alignment {
    /// At the left edge.
    #[default]
    Left,
    /// In the middle.
    Center,
    /// At the right edge.
    Right,
}

/// A color role for status, which the theme maps to a color.
#[derive(Clone, Copy, Default, PartialEq, Eq, Deserialize, Schema)]
pub(super) enum Tone {
    /// No particular meaning.
    Neutral,
    /// The main accent.
    #[default]
    Primary,
    /// Something worked.
    Success,
    /// Something needs attention.
    Warning,
    /// Something failed.
    Error,
    /// Neutral information.
    Info,
}
