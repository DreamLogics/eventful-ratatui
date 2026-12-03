//! [`Tabs`].
use super::{SelectEventsEmissions, SelectEventsEventSet, SelectEventsSignalsExt, handle};
use crate::{
    Component, Handled, focus, invalidate, mouse,
    theme::{self, Fill, Interaction},
};
use crossterm::event::{Event, KeyCode, KeyModifiers};
use ratatui_core::{
    buffer::Buffer,
    layout::{Rect, Size},
};
use std::{
    cell::{Cell, RefCell},
    rc::Rc,
};

handle! {
    /// Pages behind a row of tabs, drawn as buttons: the selected one filled.
    ///
    /// The tab row takes focus: Left/Right switch pages, wrapping around,
    /// and Home/End go to the first and last. Ctrl+PageUp and Ctrl+PageDown
    /// switch from anywhere inside, also while focus is in a page, and a
    /// click on a title switches too. Tab moves from the tab row into the
    /// page. When the page holding focus is switched away, focus moves to the
    /// tab row. Every switch by the user emits
    /// [`selected`](super::SelectEventsSignalsExt::selected) with the new
    /// index.
    ///
    /// The first row holds the titles; the selected page fills the rows
    /// below.
    ///
    /// ```
    /// use eventful_ratatui::{prelude::*, testing::Harness};
    ///
    /// let tabs = Tabs::new()
    ///     .page("User", Label::new("ada"))
    ///     .page("About", Label::new("v0.1"));
    /// let mut ui = Harness::new(tabs.clone(), 20, 2);
    /// assert_eq!(ui.lines(), ["  User     About", "ada"]);
    ///
    /// ui.key("tab").key("right");
    /// assert_eq!(tabs.selection(), 1);
    /// assert_eq!(ui.lines()[1], "v0.1");
    /// ```
    Tabs(State), events = (SelectEventsEventSet, SelectEventsSignalsExt)
}

/// A title and the content shown under it, if any.
type Page = (String, Option<Rc<dyn Component>>);

#[doc(hidden)]
pub struct State {
    pages: RefCell<Vec<Page>>,
    selected: Cell<usize>,
    /// Title areas at the last render, for clicks.
    titles: RefCell<Vec<Rect>>,
    events: SelectEventsEmissions,
}

impl Tabs {
    /// No pages yet. Tabs without pages take no focus.
    pub fn new() -> Self {
        Self(Rc::new(State {
            pages: RefCell::default(),
            selected: Cell::new(0),
            titles: RefCell::default(),
            events: SelectEventsEmissions::default(),
        }))
    }
    /// Add a page titled `title` showing `content`, after the others. The
    /// first page added is selected.
    pub fn page(self, title: impl Into<String>, content: impl Component + 'static) -> Self {
        self.0
            .pages
            .borrow_mut()
            .push((title.into(), Some(Rc::new(content))));
        self
    }
    /// Add a tab without content: use the tabs as a switcher and render the
    /// content yourself, by [`selection`](Self::selection) or on
    /// [`selected`](super::SelectEventsSignalsExt::selected). Give such tabs
    /// a one-row area.
    pub fn tab(self, title: impl Into<String>) -> Self {
        self.0.pages.borrow_mut().push((title.into(), None));
        self
    }
    /// Add a page to tabs in use, after the others, and redraw. Like
    /// [`page`](Self::page), for a `&Tabs`.
    pub fn push(&self, title: impl Into<String>, content: impl Component + 'static) {
        self.0
            .pages
            .borrow_mut()
            .push((title.into(), Some(Rc::new(content))));
        invalidate::invalidate();
    }
    /// Remove every page, and redraw. The selection keeps its index for the
    /// pages added next, so replacing the pages keeps the user on the page
    /// they were on; with fewer pages than that, the last one is selected.
    ///
    /// ```
    /// use eventful_ratatui::{prelude::*, testing::Harness};
    ///
    /// let tabs = Tabs::new().page("One", Label::new("1")).page("Two", Label::new("2"));
    /// tabs.set_selection(1);
    /// let mut ui = Harness::new(tabs.clone(), 30, 3);
    ///
    /// tabs.clear();
    /// tabs.push("First", Label::new("first"));
    /// tabs.push("Second", Label::new("second"));
    /// ui.render();
    /// assert_eq!(tabs.selection(), 1);
    /// assert!(ui.text().contains("second"));
    /// ```
    pub fn clear(&self) {
        self.0.pages.borrow_mut().clear();
        invalidate::invalidate();
    }
    /// The index of the selected page; 0 while there are no pages.
    pub fn selection(&self) -> usize {
        self.0.selected()
    }
    /// Switch to page `index` without emitting `selected`. Indices past the
    /// end are ignored. Focus inside the page switched away from moves to
    /// the tab row.
    pub fn set_selection(&self, index: usize) {
        self.0.show(index);
    }
    /// The page titles, in order.
    pub fn titles(&self) -> Vec<String> {
        self.0
            .pages
            .borrow()
            .iter()
            .map(|(t, _)| t.clone())
            .collect()
    }
}

impl Tabs {
    /// Select page `index` after the pages were replaced, without emitting
    /// `selected`: for a reload, which is no choice of the user. `same` says
    /// that it is the page that was selected, moved to another index; if it
    /// is not, focus inside the page that was selected moves to the tab row,
    /// as that page is no longer drawn.
    #[cfg(feature = "ui-files")]
    pub(crate) fn reselect(&self, index: usize, same: bool) {
        let last = self.0.pages.borrow().len().saturating_sub(1);
        self.0.selected.set(index.min(last));
        if !same && focus::within(&*self.0) && !focus::is_focused(&*self.0) {
            focus::set(&*self.0);
        }
        invalidate::invalidate();
    }
}

impl Default for Tabs {
    fn default() -> Self {
        Self::new()
    }
}

impl State {
    /// The selected index, kept inside the pages there are: pages can be
    /// replaced by fewer.
    fn selected(&self) -> usize {
        self.selected
            .get()
            .min(self.pages.borrow().len().saturating_sub(1))
    }

    /// Show page `index`. Focus inside the old page moves to the tab row,
    /// since the old page is no longer drawn.
    fn show(&self, index: usize) -> bool {
        let len = self.pages.borrow().len();
        if len == 0 || index >= len || index == self.selected() {
            return false;
        }
        if focus::within(self) && !focus::is_focused(self) {
            focus::set(self);
        }
        self.selected.set(index);
        invalidate::invalidate();
        true
    }

    fn select(&self, index: usize) {
        if self.show(index) {
            self.events.selected().emit(index);
        }
    }
}

/// Cells on either side of a tab's title.
const PADDING: u16 = 2;
/// Cells between tabs.
const GAP: u16 = 1;

impl Component for State {
    fn render(&self, area: Rect, buf: &mut Buffer) {
        let theme = theme::current();
        let row = Interaction::of(self);
        let pointer = mouse::hover_position(self);
        let pages = self.pages.borrow();
        let selected = self.selected.get().min(pages.len().saturating_sub(1));
        // Keep what is shown: an index left past the end by `clear` would
        // otherwise come back when pages are added later.
        self.selected.set(selected);
        let mut titles = Vec::new();
        let mut x = area.x;
        for (i, (title, _)) in pages.iter().enumerate() {
            // Each tab is a button: the selected one filled, the rest ghosts.
            let width = super::width(title) + 2 * PADDING;
            let rect = Rect::new(x, area.y, width, 1.min(area.height)).intersection(area);
            let state = Interaction {
                focused: row.focused && i == selected,
                hovered: pointer.is_some_and(|p| rect.contains(p)),
                disabled: false,
            };
            let style = if i == selected {
                theme.fill(Fill::Primary, state)
            } else if state.hovered {
                theme.fill(Fill::Ghost, state)
            } else {
                theme.muted()
            };
            super::paint_button(buf, rect, title, style, &theme);
            titles.push(rect);
            x = x.saturating_add(width + GAP);
        }
        *self.titles.borrow_mut() = titles;
        let content = pages.get(selected).and_then(|(_, c)| c.clone());
        drop(pages);
        if let Some(content) = content
            && area.height > 1
        {
            let body = Rect::new(area.x, area.y + 1, area.width, area.height - 1);
            content.render(body, buf);
        }
    }

    fn on_input(&self, event: &Event) -> Handled {
        let len = self.pages.borrow().len();
        if len == 0 {
            return Handled::No;
        }
        let current = self.selected();
        if let Some(position) = super::left_press(event) {
            // Only presses on the tab row reach here unhandled by a page;
            // check the titles.
            let index = self
                .titles
                .borrow()
                .iter()
                .position(|r| r.contains(position));
            if let Some(index) = index {
                self.select(index);
                focus::set(self);
                return Handled::Yes;
            }
            return Handled::No;
        }
        let Some(key) = super::key(event) else {
            return Handled::No;
        };
        let ctrl = key.modifiers == KeyModifiers::CONTROL;
        let next = (current + 1) % len;
        let previous = (current + len - 1) % len;
        let target = match key.code {
            KeyCode::PageDown if ctrl => next,
            KeyCode::PageUp if ctrl => previous,
            // Arrows only while the tab row itself has focus, so pages keep
            // their own arrow keys.
            KeyCode::Right if focus::is_focused(self) && key.modifiers.is_empty() => next,
            KeyCode::Left if focus::is_focused(self) && key.modifiers.is_empty() => previous,
            KeyCode::Home if focus::is_focused(self) => 0,
            KeyCode::End if focus::is_focused(self) => len - 1,
            _ => return Handled::No,
        };
        self.select(target);
        Handled::Yes
    }

    fn focusable(&self) -> bool {
        !self.pages.borrow().is_empty()
    }

    fn preferred_size(&self, available: Size) -> Size {
        let pages = self.pages.borrow();
        let content = pages
            .get(self.selected())
            .and_then(|(_, c)| c.clone())
            .map_or(Size::ZERO, |c| {
                c.preferred_size(Size::new(
                    available.width,
                    available.height.saturating_sub(1),
                ))
            });
        let titles: u16 = pages
            .iter()
            .map(|(t, _)| super::width(t) + 2 * PADDING + GAP)
            .sum();
        Size::new(
            titles.max(content.width).min(available.width),
            content.height + 1,
        )
    }
}
