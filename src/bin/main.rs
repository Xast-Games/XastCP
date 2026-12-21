#![no_std]
#![no_main]

extern crate alloc;

use xastcp::{board::Board, platform::Ui};
use esp_hal::{
    delay::Delay,
    main,
};
use esp_backtrace as _;

esp_bootloader_esp_idf::esp_app_desc!();
slint::include_modules!();

#[main]
fn main() -> ! {
    let mut board = Board::init();
    let mut ui = Ui::init();

    let app = AppWindow::new().unwrap();
    app.show().unwrap();

    let delay = Delay::new();
    loop {
        ui.render(&mut board.display);
        if ui.is_idle() {
            delay.delay_millis(10);
        }
    }
}