use esp_idf_hal::delay::FreeRtos;
use esp_idf_hal::ledc::{config::TimerConfig, LedcDriver, LedcTimerDriver, Resolution};
use esp_idf_hal::peripherals::Peripherals;
use esp_idf_hal::prelude::*;

fn main() {
    esp_idf_svc::sys::link_patches();

    // Bind the log crate to the ESP Logging facilities
    esp_idf_svc::log::EspLogger::initialize_default();

    // Take Peripherals
    let peripherals = Peripherals::take().unwrap();

    // Configure and Initialize LEDC Timer Driver
    let timer_driver = LedcTimerDriver::new(
        peripherals.ledc.timer0,
        &TimerConfig::default()
            .frequency(50.Hz())
            .resolution(Resolution::Bits14),
    )
    .unwrap();

    // Configure and Initialize LEDC Driver
    let mut driver = LedcDriver::new(
        peripherals.ledc.channel0,
        timer_driver,
        peripherals.pins.gpio18,
    )
    .unwrap();

        let max_duty = driver.get_max_duty();

    // Helper: convert microseconds -> duty
    let pulse = |us: u32| -> u32 {
        ((us as u64 * max_duty as u64) / 20_000u64) as u32
    };

    // ARM SEQUENCE ------------------
    driver.set_duty(pulse(2000)).unwrap(); // full throttle
    FreeRtos::delay_ms(1000);
    driver.set_duty(pulse(1000)).unwrap(); // zero throttle
    FreeRtos::delay_ms(500);

    loop {
        driver.set_duty(pulse(2000)).unwrap(); // 100%
        FreeRtos::delay_ms(2000);
    }
}