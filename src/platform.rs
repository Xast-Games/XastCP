use core::ops::Range;

use alloc::{boxed::Box, rc::Rc};
use embedded_graphics::{draw_target::DrawTarget, geometry::{Point, Size}, pixelcolor::{Rgb565, raw::RawU16}, primitives::Rectangle};
use esp_hal::time::Instant;
use slint::{
    PhysicalSize, Rgb565Pixel, platform::{
        Platform, WindowAdapter, software_renderer::{LineBufferProvider, MinimalSoftwareWindow, RepaintBufferType},
    },
};

pub const WIDTH: u32 = 240;
pub const HEIGHT: u32 = 135;

pub struct Ui {
    window: Rc<MinimalSoftwareWindow>,
    line: [Rgb565Pixel; WIDTH as usize],
}

impl Ui {
    pub fn init() -> Self {
        let window = MinimalSoftwareWindow::new(RepaintBufferType::ReusedBuffer);
        window.set_size(PhysicalSize::new(WIDTH, HEIGHT));

        slint::platform::set_platform(Box::new(EspPlatform {
            window: window.clone(),
        }))
            .expect("Ui::init() can be called only once");

        Ui {
            window,
            line: [Rgb565Pixel(0); WIDTH as usize],
        }
    }

    pub fn is_idle(&self) -> bool {
        !self.window.has_active_animations()
    }

    pub fn render<D: DrawTarget<Color = Rgb565>>(&mut self, display: &mut D) {
        slint::platform::update_timers_and_animations();
        
        let line = &mut self.line;
        self.window.draw_if_needed(|renderer| {
            renderer.render_by_line(DisplayLines { display, line });
        });
    }
}

struct EspPlatform {
    window: Rc<MinimalSoftwareWindow>,
}

impl Platform for EspPlatform {
    fn create_window_adapter(&self) -> Result<Rc<dyn WindowAdapter>, slint::PlatformError> {
        Ok(self.window.clone())
    }

    fn duration_since_start(&self) -> core::time::Duration {
        core::time::Duration::from_micros(Instant::now().duration_since_epoch().as_micros())
    }
}

struct DisplayLines<'a, D> {
    display: &'a mut D,
    line: &'a mut [Rgb565Pixel],
}

impl<D: DrawTarget<Color = Rgb565>> LineBufferProvider for DisplayLines<'_, D> {
    type TargetPixel = Rgb565Pixel;

    fn process_line(
        &mut self,
        y: usize,
        range: Range<usize>,
        render_fn: impl FnOnce(&mut [Self::TargetPixel]),
    ) {
        let buf = &mut self.line[range.clone()];
        render_fn(buf);

        let area = Rectangle::new(
            Point::new(range.start as i32, y as i32),
            Size::new(range.len() as u32, 1),
        );
        self.display
            .fill_contiguous(&area, buf.iter().map(|p| RawU16::new(p.0).into()))
            .ok();
    }
}