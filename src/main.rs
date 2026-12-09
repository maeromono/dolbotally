use std::process::exit;

use ratatui::run;

use crate::{
    dt::{DumbTallyApp, DumbTallyAppState},
    save::load_counters,
};

mod counter;
mod counterdelete;
mod counteredit;
mod counterlist;
mod dt;
mod dtmain;
mod save;

fn main() {
    let mut dt = DumbTallyApp {
        counters: load_counters().unwrap_or_default(),
        ..Default::default()
    };
    if dt.counters.counters.is_empty() {
        dt.state = DumbTallyAppState::CounterEdit;
    }
    if let Err(err) = run(|term| dt.run(term)) {
        eprintln!("!! Terminal error: {}", err);
        exit(1);
    }
}
