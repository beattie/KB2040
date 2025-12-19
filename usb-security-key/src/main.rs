#![no_std]
#![no_main]

use adafruit_kb2040::{
    entry,
    hal::{
        clocks::{init_clocks_and_plls, Clock},
        pac,
        watchdog::Watchdog,
        Sio,
    },
    Pins, XOSC_CRYSTAL_FREQ,
};
use embedded_hal::digital::v2::{InputPin, OutputPin};
use panic_halt as _;
use usb_device::{class_prelude::*, prelude::*};
use usbd_hid::descriptor::generator_prelude::*;
use usbd_hid::hid_class::HIDClass;

// TODO: Define FIDO2/U2F HID Report Descriptor
// FIDO2 uses a standardized HID descriptor for U2F authentication
// See FIDO U2F HID Protocol Specification:
// https://fidoalliance.org/specs/fido-u2f-v1.2-ps-20170411/fido-u2f-hid-protocol-v1.2-ps-20170411.html

// U2F uses a 64-byte packet format
const PACKET_SIZE: usize = 64;

#[gen_hid_descriptor(
    (collection = APPLICATION, usage_page = 0xF1D0, usage = 0x01) = {
        // TODO: Implement proper FIDO U2F descriptor
        // Usage Page: FIDO Alliance (0xF1D0)
        // Usage: U2F Authenticator Device (0x01)

        // Input/Output reports (64 bytes each)
        // (usage = 0x20,) = {
        //     #[item_settings data,variable,absolute] input_data=input;
        // };
        // (usage = 0x21,) = {
        //     #[item_settings data,variable,absolute] output_data=output;
        // };
    }
)]
pub struct U2FReport {
    pub data: [u8; PACKET_SIZE],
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

    // Set up GPIO
    let sio = Sio::new(pac.SIO);
    let pins = Pins::new(
        pac.IO_BANK0,
        pac.PADS_BANK0,
        sio.gpio_bank0,
        &mut pac.RESETS,
    );

    // TODO: Set up button for user presence detection
    // FIDO2 requires physical user interaction (button press)
    // Example: let button = pins.d3.into_pull_up_input();

    // TODO: Set up LED for status indication
    // - Solid: Waiting for user interaction
    // - Blinking: Processing request
    // - Off: Idle
    // Example: let mut led = pins.d2.into_push_pull_output();

    // TODO: Set up USB HID device
    // 1. Create USB bus allocator
    // 2. Create HID class with U2F descriptor
    // 3. Set VID/PID (use test IDs, not official FIDO Alliance IDs)
    // 4. Set manufacturer and product strings

    loop {
        // TODO: Main event loop
        // 1. Poll USB for incoming U2F commands
        // 2. Parse U2F protocol packets
        // 3. Handle U2F commands:
        //    - U2F_REGISTER: Generate and store credential
        //    - U2F_AUTHENTICATE: Verify credential and sign challenge
        //    - U2F_VERSION: Return protocol version
        // 4. Wait for button press for user presence
        // 5. Send responses back over USB

        // PROTOCOL OVERVIEW:
        // U2F commands are sent as HID reports (64 bytes)
        // Packet format:
        // - CID (4 bytes): Channel ID
        // - CMD (1 byte): Command type
        // - BCNTH/BCNTL (2 bytes): Payload length
        // - DATA (57 bytes): Payload data

        // TODO: Implement state machine for:
        // 1. IDLE - waiting for commands
        // 2. WAITING_FOR_USER - LED on, waiting for button press
        // 3. PROCESSING - handling crypto operations
        // 4. SENDING_RESPONSE - transmitting result

        // SECURITY CONSIDERATIONS:
        // - Store keys in flash memory (use upper flash sectors)
        // - Implement key handle wrapping/unwrapping
        // - Use hardware RNG if available
        // - Implement timeouts for button press
        // - Clear sensitive data from RAM after use
    }
}

// TODO: Implement helper functions:
// - parse_u2f_packet(data: &[u8]) -> U2FCommand
// - generate_key_pair() -> (PublicKey, PrivateKey)
// - sign_challenge(private_key: &PrivateKey, challenge: &[u8]) -> Signature
// - verify_signature(public_key: &PublicKey, message: &[u8], sig: &Signature) -> bool
// - store_credential(key_handle: &[u8], private_key: &PrivateKey)
// - load_credential(key_handle: &[u8]) -> Option<PrivateKey>
