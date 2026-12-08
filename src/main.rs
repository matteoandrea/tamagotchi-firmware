use embedded_graphics::draw_target::DrawTarget;
use embedded_graphics::pixelcolor::RgbColor;
use esp_idf_svc::hal::delay::Delay;
use esp_idf_svc::hal::spi::config::Config;
use esp_idf_svc::hal::{
    gpio::{AnyInputPin, PinDriver},
    peripherals::Peripherals,
    spi::{SpiDeviceDriver, SpiDriver, SpiDriverConfig},
};
use mipidsi::interface::SpiInterface;
use mipidsi::Builder;
use ui::Ui;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    // It is necessary to call this function once. Otherwise, some patches to the runtime
    // implemented by esp-idf-sys might not link properly. See https://github.com/esp-rs/esp-idf-template/issues/71
    esp_idf_svc::sys::link_patches();

    // Bind the log crate to the ESP Logging facilities
    esp_idf_svc::log::EspLogger::initialize_default();

    let peripherals = Peripherals::take()?;

    // Backlight (GPIO 45): se o `main` terminar, o driver é destruído e a luz apaga.
    let mut backlight = PinDriver::output(peripherals.pins.gpio45)?;
    backlight.set_high()?;

    // Barramento SPI: SCLK = GPIO 18, MOSI (sdo) = GPIO 13, sem MISO (sdi).
    let spi_driver = SpiDriver::new(
        peripherals.spi2,
        peripherals.pins.gpio18,
        peripherals.pins.gpio13,
        None::<AnyInputPin>,
        &SpiDriverConfig::new(),
    )?;

    let spi_device_driver =
        SpiDeviceDriver::new(spi_driver, Some(peripherals.pins.gpio12), &Config::new())?;
    let dc = PinDriver::output(peripherals.pins.gpio38)?;
    let mut buffer = [0u8; 512];

    let interface = SpiInterface::new(spi_device_driver, dc, &mut buffer);
    let mut delay = Delay::new_default();
    let mut display = Builder::new(mipidsi::models::ST7789, interface)
        .display_size(Ui::SCREEN_WIDTH, Ui::SCREEN_HEIGHT)
        .invert_colors(mipidsi::options::ColorInversion::Inverted)
        // .orientation(orientation)
        .init(&mut delay)
        .map_err(|e| format!("erro ao iniciar a tela: {:?}", e))?;

    display
        .clear(RgbColor::GREEN)
        .map_err(|e| format!("erro ao iniciar a cor da tela: {:?}", e))?;

    Ui::sun(&mut display).map_err(|e| format!("erro ao renderizar o sol: {:?}", e))?;
    std::thread::sleep(std::time::Duration::from_mins(5));

    Ok(())
}
