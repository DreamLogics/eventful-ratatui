//! [`Stack`].
use super::handle;
use crate::{Component, invalidate};
use ratatui_core::{
    buffer::Buffer,
    layout::{Constraint, Direction, Layout, Rect, Size},
};
use std::{
    cell::{Cell, RefCell},
    rc::Rc,
};

handle! {
    /// Children in a row or column, sized by ratatui [`Constraint`]s, with
    /// optional spacing. The building block for forms and screens.
    ///
    /// ```
    /// use eventful_ratatui::{prelude::*, testing::Harness};
    ///
    /// let name = TextInput::new().placeholder("Name");
    /// let form = Stack::vertical()
    ///     .spacing(1)
    ///     .child(Constraint::Length(1), name.clone())
    ///     .child(Constraint::Length(1), Checkbox::new("Subscribe"))
    ///     .fit(Button::new("Save").primary());
    /// let mut ui = Harness::new(form, 20, 5);
    /// assert!(ui.lines()[4].contains("Save"));
    ///
    /// // Tab order follows the order the children render in.
    /// ui.key("tab");
    /// assert!(name.is_focused());
    /// ```
    ///
    /// The stack itself takes no focus and draws nothing of its own.
    ///
    /// [`Constraint::Length`] sized children report their length in
    /// [`preferred_size`](crate::Component::preferred_size), so a stack
    /// inside a [`ScrollView`](super::ScrollView) scrolls correctly.
    Stack(State)
}

#[doc(hidden)]
pub struct State {
    direction: Cell<Direction>,
    spacing: Cell<u16>,
    children: RefCell<Vec<(Sizing, Rc<dyn Component>)>>,
}

/// How a child is sized along the stack's direction.
#[derive(Clone, Copy)]
enum Sizing {
    /// By a constraint.
    Fixed(Constraint),
    /// By its preferred size, measured at every render.
    Fit,
}

impl Stack {
    /// Children top to bottom.
    pub fn vertical() -> Self {
        Self::new(Direction::Vertical)
    }
    /// Children left to right.
    pub fn horizontal() -> Self {
        Self::new(Direction::Horizontal)
    }
    fn new(direction: Direction) -> Self {
        Self(Rc::new(State {
            direction: Cell::new(direction),
            spacing: Cell::new(0),
            children: RefCell::default(),
        }))
    }
    /// Add `child` after the others, sized by `constraint` along the
    /// stack's direction. Across it, every child gets the full width (or
    /// height).
    pub fn child(self, constraint: Constraint, child: impl Component + 'static) -> Self {
        self.push(constraint, child);
        self
    }
    /// Add `child` at its preferred size along the stack's direction.
    ///
    /// The size is measured at every render, from the child's
    /// [`preferred_size`](crate::Component::preferred_size) given the
    /// stack's width (or height, in a horizontal stack) and unlimited space
    /// along the direction. So it follows the child: a label whose text
    /// changes, or one that wraps into more rows when the terminal gets
    /// narrower. A child with no size of its own, whose preferred size is
    /// all it is offered, takes all the space; give that one a constraint.
    ///
    /// ```
    /// use eventful_ratatui::{prelude::*, testing::Harness};
    ///
    /// let note = Label::new("one two three").wrap();
    /// let stack = Stack::vertical().fit(note.clone()).fit(Label::new("below"));
    /// let mut ui = Harness::new(stack, 13, 4);
    /// assert_eq!(ui.lines()[1], "below");
    ///
    /// // Narrower, the note wraps and takes two rows.
    /// ui.resize(9, 4);
    /// assert_eq!(ui.lines(), ["one two", "three", "below", ""]);
    /// // And it follows the text.
    /// note.set_text("one");
    /// ui.render();
    /// assert_eq!(ui.lines()[1], "below");
    /// ```
    pub fn fit(self, child: impl Component + 'static) -> Self {
        self.push_fit(child);
        self
    }
    /// Cells between children; 0 by default.
    pub fn spacing(self, spacing: u16) -> Self {
        self.0.spacing.set(spacing);
        self
    }
    /// Add `child` to a stack in use, after the others, and redraw. Like
    /// [`child`](Self::child), for a `&Stack`.
    pub fn push(&self, constraint: Constraint, child: impl Component + 'static) {
        self.0
            .children
            .borrow_mut()
            .push((Sizing::Fixed(constraint), Rc::new(child)));
        invalidate::invalidate();
    }
    /// Add `child` to a stack in use at its preferred size, after the
    /// others, and redraw. Like [`fit`](Self::fit), for a `&Stack`.
    pub fn push_fit(&self, child: impl Component + 'static) {
        self.0
            .children
            .borrow_mut()
            .push((Sizing::Fit, Rc::new(child)));
        invalidate::invalidate();
    }
    /// Change the cells between the children of a stack in use, and redraw.
    pub fn set_spacing(&self, spacing: u16) {
        self.0.spacing.set(spacing);
        invalidate::invalidate();
    }
    /// Lay the children of a stack in use out the other way, and redraw:
    /// [`Direction::Vertical`] for top to bottom, [`Direction::Horizontal`]
    /// for left to right. The children keep their constraints, which now
    /// size them along the new direction.
    ///
    /// ```
    /// use eventful_ratatui::{prelude::*, testing::Harness};
    ///
    /// let stack = Stack::horizontal()
    ///     .child(Constraint::Length(3), Label::new("a"))
    ///     .child(Constraint::Length(3), Label::new("b"));
    /// let mut ui = Harness::new(stack.clone(), 6, 6);
    /// assert_eq!(ui.lines()[0], "a  b");
    ///
    /// stack.set_direction(Direction::Vertical);
    /// ui.render();
    /// assert_eq!(ui.lines()[0], "a");
    /// assert_eq!(ui.lines()[3], "b");
    /// ```
    pub fn set_direction(&self, direction: Direction) {
        self.0.direction.set(direction);
        invalidate::invalidate();
    }
    /// Remove every child, and redraw.
    pub fn clear(&self) {
        self.0.children.borrow_mut().clear();
        invalidate::invalidate();
    }
}

impl Component for State {
    fn render(&self, area: Rect, buf: &mut Buffer) {
        let children = self.children.borrow().clone();
        let direction = self.direction.get();
        // What a fitted child is offered: the stack's size across, and no
        // limit along.
        let offered = match direction {
            Direction::Vertical => Size::new(area.width, u16::MAX),
            Direction::Horizontal => Size::new(u16::MAX, area.height),
        };
        let constraints = children.iter().map(|(sizing, child)| match sizing {
            Sizing::Fixed(constraint) => *constraint,
            Sizing::Fit => {
                let size = child.preferred_size(offered);
                Constraint::Length(match direction {
                    Direction::Vertical => size.height,
                    Direction::Horizontal => size.width,
                })
            }
        });
        let areas = Layout::default()
            .direction(direction)
            .spacing(self.spacing.get())
            .constraints(constraints)
            .split(area);
        for ((_, child), area) in children.iter().zip(areas.iter()) {
            child.render(*area, buf);
        }
    }
    fn preferred_size(&self, available: Size) -> Size {
        let children = self.children.borrow();
        let gaps = self.spacing.get() * children.len().saturating_sub(1) as u16;
        let mut along: u16 = gaps;
        let mut across: u16 = 0;
        for (sizing, child) in children.iter() {
            let size = child.preferred_size(available);
            let (main, cross) = match self.direction.get() {
                Direction::Vertical => (size.height, size.width),
                Direction::Horizontal => (size.width, size.height),
            };
            let main = match *sizing {
                Sizing::Fixed(Constraint::Length(n) | Constraint::Min(n)) => n,
                Sizing::Fixed(Constraint::Max(n)) => main.min(n),
                Sizing::Fixed(_) | Sizing::Fit => main,
            };
            along = along.saturating_add(main);
            across = across.max(cross);
        }
        match self.direction.get() {
            Direction::Vertical => Size::new(across.min(available.width), along),
            Direction::Horizontal => Size::new(along, across.min(available.height)),
        }
    }
}
