# KB2040 Rust Projects

A Cargo workspace containing embedded Rust projects for the Adafruit KB2040 (RP2040-based board).

## Project Structure

This workspace contains four projects:

1. **blink** - Working example: Simple LED blink (fully implemented)
2. **mouse-wiggler** - Template: USB HID mouse device that prevents screen timeout
3. **usb-security-key** - Template: FIDO2/U2F-compatible security token
4. **data-logger** - Template: Environmental data logger with sensor support

## Prerequisites

### Required Tools

```bash
# Install Rust target for ARM Cortex-M0+
rustup target add thumbv6m-none-eabi

# Install UF2 flashing tool
cargo install elf2uf2-rs
```

## Building Projects

Each project can be built independently from the workspace root:

```bash
# Build a specific project
cargo build --release -p blink
cargo build --release -p mouse-wiggler
cargo build --release -p usb-security-key
cargo build --release -p data-logger

# Or build all projects
cargo build --release
```

## Flashing to KB2040

### Automatic Flashing (Recommended)

1. Hold the BOOT button on your KB2040
2. Press and release the RESET button while holding BOOT
3. Release BOOT (the board appears as RPI-RP2 USB drive)
4. Run:

```bash
cargo run --release -p blink
# Or for other projects:
cargo run --release -p mouse-wiggler
cargo run --release -p usb-security-key
cargo run --release -p data-logger
```

### Manual Flashing

```bash
# Build the project
cargo build --release -p blink

# Convert to UF2
elf2uf2-rs target/thumbv6m-none-eabi/release/blink output.uf2

# Enter bootloader mode, then copy
cp output.uf2 /media/RPI-RP2/
```

---

## Project Details

### 1. Blink (Fully Implemented)

**Status:** Ready to use

Simple LED blink example demonstrating basic GPIO control.

**Hardware Setup:**
- Connect LED + resistor (220-330Ω) between D2 pin and GND
- D2 is the anode (+), GND is the cathode (-)

**Expected Behavior:**
- LED blinks on/off every 500ms

**File:** `blink/src/main.rs`

---

### 2. Mouse Wiggler (Template)

**Status:** Template with TODOs

USB HID mouse device that sends periodic small movements to prevent screen lock/screensaver.

**Implementation Tasks:**
- [ ] Complete HID mouse report descriptor
- [ ] Set up USB device with proper VID/PID
- [ ] Implement timer-based movement triggering
- [ ] Create movement pattern (circular, random, or back-and-forth)
- [ ] Add LED status indicator
- [ ] Configure movement interval (default: 30-60 seconds)

**Hardware Setup:**
- Optional: LED on D2 for activity indication
- USB connection provides power and HID interface

**Use Cases:**
- Prevent screen timeout during presentations
- Keep systems active during long builds/deployments
- Testing screensaver behavior

**File:** `mouse-wiggler/src/main.rs`

**References:**
- [USB HID Usage Tables](https://www.usb.org/sites/default/files/hut1_21_0.pdf)
- [usbd-hid documentation](https://docs.rs/usbd-hid/latest/usbd_hid/)

---

### 3. USB Security Key (Template)

**Status:** Template with TODOs

FIDO2/U2F-compatible security token for two-factor authentication.

**Implementation Tasks:**
- [ ] Implement FIDO U2F HID report descriptor
- [ ] Parse U2F protocol packets (64-byte format)
- [ ] Handle U2F commands:
  - [ ] U2F_REGISTER - Generate and store credentials
  - [ ] U2F_AUTHENTICATE - Verify credentials and sign challenges
  - [ ] U2F_VERSION - Return protocol version
- [ ] Add button for user presence confirmation
- [ ] Implement LED status indicators
- [ ] Add cryptographic functions (key generation, signing)
- [ ] Implement secure storage in flash memory
- [ ] Add timeout handling

**Hardware Setup:**
- Button on D3 (pull-up) for user presence confirmation
- LED on D2 for status (idle/waiting/processing)
- USB connection for HID interface

**Security Considerations:**
- Store private keys in upper flash sectors
- Implement key handle wrapping/unwrapping
- Use hardware RNG for key generation
- Clear sensitive data from RAM after use
- Implement button press timeouts

**Use Cases:**
- Two-factor authentication for web services
- Hardware-based credential storage
- Learning cryptographic protocols

**File:** `usb-security-key/src/main.rs`

**References:**
- [FIDO U2F HID Protocol](https://fidoalliance.org/specs/fido-u2f-v1.2-ps-20170411/fido-u2f-hid-protocol-v1.2-ps-20170411.html)
- [FIDO U2F Raw Message Formats](https://fidoalliance.org/specs/fido-u2f-v1.2-ps-20170411/fido-u2f-raw-message-formats-v1.2-ps-20170411.html)

**Recommended Crypto Crates:**
```toml
sha2 = { version = "0.10", default-features = false }
hmac = { version = "0.12", default-features = false }
ed25519-dalek = { version = "2", default-features = false, features = ["u32_backend"] }
```

---

### 4. Data Logger (Template)

**Status:** Template with TODOs

Environmental data logger that records sensor readings with timestamps.

**Implementation Tasks:**
- [ ] Choose and integrate sensor(s):
  - [ ] BME280 (temperature, humidity, pressure via I2C)
  - [ ] DHT11/DHT22 (temperature, humidity via GPIO)
  - [ ] DS18B20 (temperature via 1-Wire)
- [ ] Set up sensor communication (I2C, SPI, or 1-Wire)
- [ ] Implement storage backend:
  - [ ] Option A: SD card via SPI
  - [ ] Option B: Onboard flash memory
  - [ ] Option C: USB serial streaming
- [ ] Create logging loop with configurable interval
- [ ] Add USB serial interface for:
  - [ ] Real-time data viewing
  - [ ] Log retrieval
  - [ ] Configuration commands
- [ ] Implement CSV or binary log format
- [ ] Add LED activity indicator

**Hardware Setup Options:**

**Option 1: I2C Sensor (BME280)**
```
BME280 VCC → KB2040 3.3V
BME280 GND → KB2040 GND
BME280 SDA → KB2040 SDA
BME280 SCL → KB2040 SCL
```

**Option 2: SD Card (SPI)**
```
SD Card VCC  → KB2040 3.3V
SD Card GND  → KB2040 GND
SD Card MISO → KB2040 MISO
SD Card MOSI → KB2040 MOSI
SD Card SCK  → KB2040 SCK
SD Card CS   → KB2040 D10 (or any GPIO)
```

**USB Serial Commands (to implement):**
- `D` - Dump all stored logs
- `C` - Clear log storage
- `S` - Show current sensor reading
- `I <seconds>` - Set log interval

**Use Cases:**
- Temperature monitoring
- Home weather station
- Greenhouse monitoring
- Cold chain monitoring

**File:** `data-logger/src/main.rs`

**Recommended Sensor Crates:**
```toml
bme280 = "0.4"              # BME280 I2C sensor
dht-sensor = "0.2"          # DHT11/DHT22
ds18b20 = "0.1"             # DS18B20 1-Wire
embedded-sdmmc = "0.7"      # SD card
sequential-storage = "0.6"  # Flash storage
```

---

## Shared Configuration

All projects share the same build configuration:

### `.cargo/config.toml`
- Target: `thumbv6m-none-eabi` (ARM Cortex-M0+)
- Runner: `elf2uf2-rs -d` (automatic UF2 flashing)
- Linker script: `link.x` (from rp2040-hal)

### `memory.x`
- Flash: 2MB (0x10000100 - 0x10200000)
- RAM: 256KB (0x20000000 - 0x20040000)
- Boot2: 256 bytes (RP2040 second-stage bootloader)

## Development Tips

### Debugging
- Use `defmt` for logging (already configured)
- View logs via `probe-rs` or RTT
- Use LED patterns for visual debugging

### Code Size Optimization
All projects use release profile optimizations:
- `opt-level = "z"` - Optimize for size
- `lto = true` - Link-time optimization
- `debug = true` - Keep debug info for better stack traces

### USB Development
- Always poll USB regularly in the main loop
- Handle USB suspend/resume events
- Use proper USB descriptors (VID/PID)
- Test with `lsusb` on Linux or Device Manager on Windows

## Resources

- [Adafruit KB2040 Documentation](https://learn.adafruit.com/adafruit-kb2040)
- [RP2040 Datasheet](https://datasheets.raspberrypi.com/rp2040/rp2040-datasheet.pdf)
- [adafruit-kb2040 crate](https://docs.rs/adafruit-kb2040)
- [rp2040-hal documentation](https://docs.rs/rp2040-hal)
- [usb-device documentation](https://docs.rs/usb-device)
- [Embedded Rust Book](https://docs.rust-embedded.org/book/)

## Troubleshooting

**Build errors:**
- Ensure `thumbv6m-none-eabi` target is installed
- Update dependencies: `cargo update`
- Clean build: `cargo clean`

**Flashing issues:**
- Verify KB2040 is in bootloader mode (RPI-RP2 drive visible)
- Try manual UF2 copy method
- Check USB cable supports data (not just power)

**USB not detected:**
- Check USB descriptors (VID/PID)
- Ensure USB polling in main loop
- Try different USB port
- Check with `lsusb -v` (Linux) for details

## License

MIT OR Apache-2.0

## Contributing

Each template includes detailed TODOs and comments. Start by:
1. Reading through the template code
2. Uncommenting TODO sections
3. Implementing one feature at a time
4. Testing on hardware frequently
5. Adding your own improvements

Happy embedded Rust development!
