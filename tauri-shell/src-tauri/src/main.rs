#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]
mod app;
mod commands;
mod server;
#[cfg(test)]
mod tests;
mod workspace;
fn main() {
    app::run();
}
