#![no_std]
#![no_main]

extern crate alloc;

use xastcp::{board::Board, input::Input, platform::Ui};
use esp_hal::{
    delay::Delay,
    main,
};
use esp_backtrace as _;

esp_bootloader_esp_idf::esp_app_desc!();
slint::include_modules!();

#[main]
fn main() -> ! {
    let Board { mut display, keyboard } = Board::init();
    let mut ui = Ui::init();
    let mut input = Input::new(keyboard);

    let app = AppWindow::new().unwrap();
    app.show().unwrap();

    let mut presses = 0;
    let delay = Delay::new();
    
    loop {
        for key in input.poll() {
            presses += 1;
            app.set_last_key(slint::format!("{key:?}"));
            app.set_presses(presses);
        }

        ui.render(&mut display);
        if ui.is_idle() {
            delay.delay_millis(10);
        }
    }
}