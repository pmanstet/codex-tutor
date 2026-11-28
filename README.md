# Solar weather station prototype

The prototype uses a Pico 2, an 868 MHz LoRa module, a BME280 and a monochrome
e-paper display. The board uses a two-layer carrier with plug-in modules. The 1 km link is a
site acceptance target. The receiving server is outside scope.

## Deliverables

- [Carrier schematic](hardware/schematic.md) and [pin wiring](hardware/connections.csv)
- [PCB and fabrication archive](hardware/pcb/README.md) and [assembly layout](hardware/layout.md)
- [Board and system bill of materials](hardware/bom.csv) and [shopping checklist](hardware/shopping.md)
- [OpenSCAD enclosure](enclosure/station.scad)
- [Embassy application core](firmware/src/lib.rs)

## Enclosure

Export body and lid with OpenSCAD using `-D 'part="body"'` and
`-D 'part="lid"'` respectively. Cut the clear window using the window
part dimensions and bond it continuously to the recess. Fit a continuous
silicone gasket, sealed button, glands and M6 metal nut. Fit the Adafruit 5366
Voltaic P126 panel in the external lid tray on UV-rated adhesive strips.
Route the lead out through the tray notch and back into the charger through
the panel cable gland with a drip loop. Check the physical cable exit before
bonding the panel. The lid and body STL files are in enclosure/stl. Keep the BME280
outside the sealed volume under a ventilated radiation shield. Water
resistance requires a leak test of the assembled enclosure. The display
vendor specifies a 0–50 °C refresh range.

## Firmware status

The Pico 2 firmware includes BME280 forced-mode sampling and compensation,
RFM95W JSON telemetry once per minute, and Waveshare V4 refresh on button press.
It sleeps the radio between transmissions and uses Embassy executor idle.
RP2350 deep sleep, OTA and a flashable release are pending.

Build from the firmware directory after installing the Rust target.

```sh
rustup target add thumbv8m.main-none-eabihf
cargo build --release
```

The receiver must use raw LoRa at 868.1 MHz, SF7, 125 kHz bandwidth, CR 4/5,
sync word 0x12, an explicit header and payload CRC. The payload is UTF-8 JSON.

For OTA, reserve flash for a bootloader, active image, staging image and
persistent boot state. Receive authenticated chunks during scheduled radio
windows, verify the completed signed image and version before activation,
and confirm the new firmware only after startup checks. Exercise interrupted
downloads and rollback with SWD recovery available.

Before outdoor operation, qualify the solar and battery system over the
expected temperatures, measure sleep and burst current, and verify the local
channel and airtime constraints against measured packet airtime. Confirm
the receive settings and on-site link margin before fixing the radio profile.

## Hardware references

- [Voltaic P126 dimensions and electrical specifications](https://www.adafruit.com/product/5366)
- [HopeRF RFM95W register and module documentation](https://cdn.sparkfun.com/assets/a/9/6/1/0/RFM95W-V2.0.pdf)

- [Raspberry Pi Pico 2 datasheet](https://pip-assets.raspberrypi.com/categories/1005-raspberry-pi-pico-2/documents/RP-008299-DS-2-pico-2-datasheet.pdf)
- [Adafruit BQ24074 power-path guide](https://cdn-learn.adafruit.com/downloads/pdf/adafruit-bq24074-universal-usb-dc-solar-charger-breakout.pdf)
- [Waveshare display manual](https://www.waveshare.com/wiki/2.13inch_e-Paper_HAT_Manual)
