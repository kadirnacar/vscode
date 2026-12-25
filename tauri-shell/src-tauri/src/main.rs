#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]
mod app;
mod commands;
mod server;
mod workspace;
#[cfg(test)]
mod tests;
fn main() { app::run(); }
