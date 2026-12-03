//! Worker progress shown as a list and a progress bar, laid out in a UI
//! file: `ui/dashboard.ui.crod` holds the presentation, this file the
//! behaviour.
//!
//! Run with `cargo run -p dashboard`; `r` imports again, `q` quits. While it
//! runs, edit the UI file and save to see the layout change, and make the
//! terminal narrower than 60 columns for the `<compact>` arrangement.
use eventful_ratatui::{prelude::*, ui::Screen, ui::UiFile};
use eventful_rs::*;
use std::{cell::Cell, time::Duration};
mod importer;
use importer::*;

declare_shard!(Ui, runtime = main);

/// The UI file, in the source tree so that edits show while the example
/// runs. An installed program would embed it with `include_str!`.
const UI: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/ui/dashboard.ui.crod");
/// Narrower than this, the screen uses its `<compact>` variant.
const COMPACT_BELOW: u16 = 60;

/// The dashboard's key bindings. Each chord queues the event; `Dashboard`
/// handles it like any other. The list handles its own keys.
#[key_events]
trait DashKeys {
    #[key("r")]
    fn restart(&self);
    #[key("q", "esc")]
    fn quit(&self) {
        quit();
    }
}

#[eventful(shard = Ui)]
struct Dashboard {
    /// The layout, from the UI file.
    screen: Screen,
    // Components of the screen, found by their key in the file.
    list: List,
    progress: ProgressBar,
    status: Badge,
    again: Button,
    total: Cell<usize>,
    running: Cell<bool>,
    compact: Cell<bool>,
    importer: ShardRcHandle<Importer>,
    keys: DashKeysBridge,
}

impl DashKeys for Dashboard {
    fn restart(&self) {
        self.import_again();
    }
}

impl ImportEvents for Dashboard {
    fn started(&self, total: usize) {
        self.list.set_items(Vec::<String>::new());
        self.total.set(total);
        self.running.set(true);
        self.progress.set_value(Some(0.0));
        self.status.set_text("importing");
        self.status.set_tone(Tone::Info);
        self.again.set_enabled(false);
    }
    fn imported(&self, name: String) {
        self.list.push(name);
        let total = self.total.get().max(1);
        self.progress
            .set_value(Some(self.list.len() as f64 / total as f64));
    }
    fn finished(&self) {
        self.running.set(false);
        self.status.set_text("done");
        self.status.set_tone(Tone::Success);
        self.again.set_enabled(true);
    }
}

impl Dashboard {
    fn import_again(&self) {
        if !self.running.get() {
            self.importer.start();
        }
    }
}

impl Component for Dashboard {
    fn render(&self, area: Rect, buf: &mut Buffer) {
        // The arrangement follows the width. The components stay the same
        // ones, so the selection and a dragged divider survive the switch.
        let compact = area.width < COMPACT_BELOW;
        if self.compact.get() != compact {
            let variants: &[&str] = if compact { &["compact"] } else { &[] };
            // This fails only while the file is being edited into something
            // wrong. The screen then stays as it was, and the next frame
            // tries again.
            if self.screen.set_variants(variants).is_ok() {
                self.compact.set(compact);
            }
        }
        self.screen.render(area, buf);
        // A saved file that does not load keeps the last good screen; say
        // why over the last rows.
        if let Some(error) = self.screen.watch_error() {
            let rows = area.height.min(5);
            let area = Rect::new(area.x, area.bottom() - rows, area.width, rows);
            Clear.render(area, buf);
            Paragraph::new(error.to_string())
                .red()
                .wrap(Wrap { trim: true })
                .render(area, buf);
        }
    }
    fn on_input(&self, event: &InputEvent) -> Handled {
        self.keys.dispatch(event)
    }
}

#[sharded_main(Ui)]
async fn main() -> eventful_ratatui::Result<()> {
    let importer = Importer::new().await?;
    let screen = UiFile::open(UI)?
        .variants(["compact"])
        .screen("dashboard")?;
    // Follow edits of the file while the example runs.
    screen.watch(Duration::from_millis(300));
    let dash = Dashboard::bind_local(Dashboard {
        list: screen.get("list")?,
        progress: screen.get("progress")?,
        status: screen.get("status")?,
        again: screen.get("again")?,
        screen,
        total: Cell::new(0),
        running: Cell::new(false),
        compact: Cell::new(false),
        importer: importer.clone(),
        keys: DashKeysBridge::new(),
        events: Default::default(),
    })?;
    let _subscriptions = [
        importer.events().role::<()>().connect(&dash).scoped(),
        dash.keys.connect_to(&dash).scoped(),
    ];
    let _again = dash
        .again
        .clicked()
        .with_receiver(&dash)
        .connect(Dashboard::import_again)
        .scoped();
    dash.list.focus();
    importer.start();
    Tui::new().mouse(true).run(&dash).await
}
