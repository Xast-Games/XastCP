use mipidsi::{Builder, interface::SpiInterface, models::ST7789, options::{ColorInversion, Orientation, Rotation}};
use embedded_hal_bus::spi::ExclusiveDevice;
use esp_hal::{Blocking, delay::Delay, gpio::{Level, Output, OutputConfig}, spi::master::{Config, Spi}, time::Rate};
use embedded_hal_bus::spi::NoDelay;
use alloc::boxed::Box;


pub type Lcd = mipidsi::Display<
    SpiInterface<'static, 
        ExclusiveDevice<
            Spi<'static, Blocking>, 
            Output<'static>, 
            NoDelay
        >, 
        Output<'static>,
    >,
    ST7789,
    Output<'static>,
>;

pub struct Board {
    pub display: Lcd,
    _backlight: Output<'static>,
}

impl Board {
    pub fn init() -> Self {
        let p = esp_hal::init(esp_hal::Config::default());

        esp_alloc::heap_allocator!(size: 64 * 1024);

        let _backlight = Output::new(p.GPIO38, Level::High, OutputConfig::default());
        let spi = Spi::new(p.SPI2, Config::default().with_frequency(Rate::from_mhz(40)))
            .unwrap()
            .with_sck(p.GPIO36)
            .with_mosi(p.GPIO35);

        let cs = Output::new(p.GPIO37, Level::High, OutputConfig::default());
        let dc = Output::new(p.GPIO34, Level::Low, OutputConfig::default());
        let rst = Output::new(p.GPIO33, Level::High, OutputConfig::default());
        let spi_device = ExclusiveDevice::new_no_delay(spi, cs).unwrap();

        let buffer: &'static mut [u8; 512] = Box::leak(Box::new([0u8; 512]));
        let interface = SpiInterface::new(spi_device, dc, buffer.as_mut_slice());

        let display = Builder::new(ST7789, interface)
            .display_size(135, 240)
            .display_offset(52, 40)
            .invert_colors(ColorInversion::Inverted)
            .orientation(Orientation::new().rotate(Rotation::Deg90))
            .reset_pin(rst)
            .init(&mut Delay::new())
            .unwrap();

        Board { display, _backlight }
    }
}