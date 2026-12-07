#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod audio;
mod game;
mod ui;

use macroquad::prelude::*;

use crate::ui::App;

fn window_conf() -> Conf {
    Conf {
        window_title: "Reflux Roulette — The Pandemonium Tavern".to_owned(),
        window_width: 1280,
        window_height: 720,
        window_resizable: true,
        high_dpi: true,
        ..Default::default()
    }
}

#[macroquad::main(window_conf)]
async fn main() {
    let mut app = App::load().await;
    loop {
        let dt = get_frame_time();
        app.update(dt);
        app.draw();
        if app.should_quit() {
            break;
        }
        next_frame().await;
    }
}
