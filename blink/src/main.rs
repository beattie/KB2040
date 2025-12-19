#![no_std]
#![no_main]

use adafruit_kb2040::{
    entry,
    hal::{
        clocks::{init_clocks_and_plls, Clock},
        pac,
        pio::PIOExt,
        watchdog::Watchdog,
        Sio, Timer,
    },
    Pins, XOSC_CRYSTAL_FREQ,
};
use cortex_m::delay::Delay;
use embedded_hal::digital::v2::OutputPin;
use panic_halt as _;
use smart_leds::{brightness, SmartLedsWrite, RGB8};
use ws2812_pio::Ws2812;

#[entry]
fn main() -> ! {
    // Grab our singleton objects
    let mut pac = pac::Peripherals::take().unwrap();
    let core = pac::CorePeripherals::take().unwrap();

    // Set up the watchdog driver - needed by the clock setup code
    let mut watchdog = Watchdog::new(pac.WATCHDOG);

    // Configure the clocks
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

    // Set up delay provider
    let mut delay = Delay::new(core.SYST, clocks.system_clock.freq().to_Hz());

    // The single-cycle I/O block controls our GPIO pins
    let sio = Sio::new(pac.SIO);

    // Set the pins to their default state
    let pins = Pins::new(
        pac.IO_BANK0,
        pac.PADS_BANK0,
        sio.gpio_bank0,
        &mut pac.RESETS,
    );

    // Configure D2 pin as an output (connect an LED with resistor here)
    // D2 corresponds to GPIO0 on the RP2040
    let mut led_pin = pins.d2.into_push_pull_output();

    // Set up the NeoPixel (WS2812) on the built-in LED
    // KB2040 has a NeoPixel on the neopixel pin
    let timer = Timer::new(pac.TIMER, &mut pac.RESETS, &clocks);
    let (mut pio, sm0, _, _, _) = pac.PIO0.split(&mut pac.RESETS);

    let mut ws = Ws2812::new(
        pins.neopixel.into_function(),
        &mut pio,
        sm0,
        clocks.peripheral_clock.freq(),
        timer.count_down(),
    );

    // Define some colors
    let red = RGB8::new(255, 0, 0);
    let green = RGB8::new(0, 255, 0);
    let blue = RGB8::new(0, 0, 255);
    let yellow = RGB8::new(255, 255, 0);
    let cyan = RGB8::new(0, 255, 255);
    let magenta = RGB8::new(255, 0, 255);
    let white = RGB8::new(255, 255, 255);
    let off = RGB8::new(0, 0, 0);

    let colors = [red, green, blue, yellow, cyan, magenta, white];
    let mut color_index = 0;

    // Blink both the external LED and cycle NeoPixel colors
    loop {
        // Turn on external LED
        led_pin.set_high().unwrap();

        // Set NeoPixel to current color with reduced brightness (20%)
        ws.write(brightness(core::iter::once(colors[color_index]), 10))
            .unwrap();
        delay.delay_ms(500);

        // Turn off external LED
        led_pin.set_low().unwrap();

        if false {
            // Turn off NeoPixel
            ws.write(core::iter::once(off)).unwrap();
        }

        delay.delay_ms(500);

        // Move to next color
        color_index = (color_index + 1) % colors.len();
    }
}
