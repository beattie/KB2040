#![no_std]
#![no_main]

use adafruit_kb2040::{
    entry,
    hal::{
        clocks::{init_clocks_and_plls, Clock},
        pac,
        watchdog::Watchdog,
        Timer,
        Sio,
    },
    Pins, XOSC_CRYSTAL_FREQ,
};
use embedded_hal::digital::v2::OutputPin;
use panic_halt as _;

// TODO: Import sensor libraries when added to Cargo.toml

// Data structure for a single log entry
#[derive(Debug, Clone, Copy)]
struct LogEntry {
    timestamp: u64,      // Milliseconds since boot
    temperature: i16,    // Temperature in 0.1°C (e.g., 235 = 23.5°C)
    humidity: u16,       // Humidity in 0.1% (e.g., 450 = 45.0%)
    // TODO: Add more fields as needed (pressure, light level, etc.)
}

#[entry]
fn main() -> ! {
    // Hardware initialization
    let mut pac = pac::Peripherals::take().unwrap();
    let core = pac::CorePeripherals::take().unwrap();

    let mut watchdog = Watchdog::new(pac.WATCHDOG);

    let clocks = init_clocks_and_plls(
        XOSC_CRYSTAL_FREQ,
        pac.XOSC,
        pac.CLOCKS,
        pac.PLL_SYS,
        pac.PLL_USB,
        &mut pac.RESETS,
        &mut watchdog,
    )
    .ok()
    .unwrap();

    // Set up timer for timestamping
    let timer = Timer::new(pac.TIMER, &mut pac.RESETS, &clocks);

    // Set up GPIO
    let sio = Sio::new(pac.SIO);
    let pins = Pins::new(
        pac.IO_BANK0,
        pac.PADS_BANK0,
        sio.gpio_bank0,
        &mut pac.RESETS,
    );

    // TODO: Set up status LED
    // Example: let mut led = pins.d2.into_push_pull_output();

    // TODO: Set up I2C for sensors (if using I2C sensors like BME280)
    // Example:
    // let sda_pin = pins.sda.into_function();
    // let scl_pin = pins.scl.into_function();
    // let i2c = hal::I2C::i2c0(
    //     pac.I2C0,
    //     sda_pin,
    //     scl_pin,
    //     400.kHz(),
    //     &mut pac.RESETS,
    //     &clocks.system_clock,
    // );

    // TODO: Set up SPI for SD card or external flash
    // Example:
    // let spi_sclk = pins.sclk.into_function();
    // let spi_mosi = pins.mosi.into_function();
    // let spi_miso = pins.miso.into_function();
    // let spi_cs = pins.d10.into_push_pull_output();
    // let spi = hal::Spi::<_, _, _, 8>::new(pac.SPI0, (spi_mosi, spi_miso, spi_sclk));

    // TODO: Initialize sensor(s)
    // Example for BME280:
    // let mut bme280 = BME280::new(i2c, bme280::Address::default());
    // bme280.init(&mut delay).unwrap();

    // TODO: Initialize storage
    // Option 1: Use onboard flash (RP2040 has 2MB, can use upper sectors)
    // Option 2: Use SD card via SPI
    // Option 3: Send data over USB serial for logging on PC

    // TODO: Set up USB serial for data output/debugging
    // This allows viewing logs in real-time via serial monitor

    // Logging configuration
    let log_interval_ms = 60_000; // Log every 60 seconds
    let mut last_log_time = 0u64;

    loop {
        // TODO: Main logging loop

        // 1. Check if it's time to log
        let current_time = timer.get_counter().ticks();

        // if current_time - last_log_time >= log_interval_ms {
        //     last_log_time = current_time;
        //
        //     // 2. Read sensor data
        //     // let measurement = bme280.measure(&mut delay).unwrap();
        //     // let temp = (measurement.temperature * 10.0) as i16;
        //     // let humidity = (measurement.humidity * 10.0) as u16;
        //
        //     // 3. Create log entry
        //     // let entry = LogEntry {
        //     //     timestamp: current_time,
        //     //     temperature: temp,
        //     //     humidity: humidity,
        //     // };
        //
        //     // 4. Store log entry
        //     // Option A: Write to SD card in CSV format
        //     // Option B: Write to flash memory
        //     // Option C: Send over USB serial
        //
        //     // 5. Toggle LED to indicate activity
        //     // led.toggle().unwrap();
        // }

        // TODO: Handle USB serial commands (optional)
        // - 'D': Dump all stored logs
        // - 'C': Clear log storage
        // - 'S': Show current sensor reading
        // - 'I': Change log interval

        // Small delay to prevent busy-looping
        // cortex_m::asm::wfi(); // Wait for interrupt (low power)
    }
}

// TODO: Implement storage functions
// fn write_log_to_flash(entry: &LogEntry) -> Result<(), Error> { ... }
// fn read_logs_from_flash() -> Result<Vec<LogEntry>, Error> { ... }
// fn format_log_as_csv(entry: &LogEntry) -> heapless::String<64> { ... }

// HARDWARE SETUP OPTIONS:
//
// Option 1: I2C Sensor (BME280)
// - Connect SDA to KB2040 SDA pin
// - Connect SCL to KB2040 SCL pin
// - Connect VCC to 3.3V
// - Connect GND to GND
//
// Option 2: 1-Wire Sensor (DS18B20)
// - Connect DATA to any GPIO pin (e.g., D3)
// - Connect VCC to 3.3V (with 4.7kΩ pull-up on DATA line)
// - Connect GND to GND
//
// Option 3: SD Card (SPI)
// - Connect MISO to MISO pin
// - Connect MOSI to MOSI pin
// - Connect SCK to SCK pin
// - Connect CS to any GPIO pin (e.g., D10)
// - Connect VCC to 3.3V
// - Connect GND to GND
