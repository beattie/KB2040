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
use panic_halt as _;
use usb_device::{class_prelude::*, prelude::*};
use usbd_hid::descriptor::generator_prelude::*;
use usbd_hid::hid_class::HIDClass;

// TODO: Define HID Mouse Report descriptor
// The report should include:
// - X/Y movement (relative)
// - Button states (left, right, middle)
// Reference: https://docs.rs/usbd-hid/latest/usbd_hid/descriptor/generator_prelude/index.html

#[gen_hid_descriptor(
    (collection = APPLICATION, usage_page = GENERIC_DESKTOP, usage = MOUSE) = {
        // TODO: Add mouse descriptor fields here
        // Example fields to implement:
        // (collection = PHYSICAL, usage = POINTER) = {
        //     (usage_page = BUTTON, usage_min = BUTTON_1, usage_max = BUTTON_3) = {
        //         #[packed_bits 3] #[item_settings data,variable,absolute] buttons=input;
        //     };
        //     (usage_page = GENERIC_DESKTOP,) = {
        //         (usage = X,) = {
        //             #[item_settings data,variable,relative] x=input;
        //         };
        //         (usage = Y,) = {
        //             #[item_settings data,variable,relative] y=input;
        //         };
        //     };
        // };
    }
)]
pub struct MouseReport {
    pub buttons: u8,
    pub x: i8,
    pub y: i8,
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

    // TODO: Set up USB device
    // 1. Create USB bus allocator
    // 2. Create HID class with mouse descriptor
    // 3. Create USB device with VID/PID
    // Reference: https://docs.rs/usb-device/latest/usb_device/

    // TODO: Set up timer for periodic mouse movement
    // Use Timer to track when to send mouse movements
    let timer = Timer::new(pac.TIMER, &mut pac.RESETS, &clocks);

    // TODO: Set up LED indicator (optional)
    // Use one of the KB2040 pins to show activity
    let sio = Sio::new(pac.SIO);
    let pins = Pins::new(
        pac.IO_BANK0,
        pac.PADS_BANK0,
        sio.gpio_bank0,
        &mut pac.RESETS,
    );

    // Example: let mut led = pins.d2.into_push_pull_output();

    loop {
        // TODO: Implement main loop
        // 1. Poll USB device regularly
        // 2. Check timer to see if it's time to move mouse
        // 3. Send mouse movement reports (small movements in a circle or random pattern)
        // 4. Toggle LED to show activity

        // Example wiggle pattern every 30 seconds:
        // - Move 1 pixel right, then 1 pixel left
        // - Or: Move in a small circle
        // - Or: Random small movements

        // HINT: Use timer.get_counter() to track time
        // HINT: Mouse movements should be small (1-5 pixels)
        // HINT: Don't move too frequently (every 30-60 seconds is typical)
    }
}
