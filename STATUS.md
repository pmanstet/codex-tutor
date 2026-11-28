# Solar weather station status

The project has a routed prototype PCB, board-specific Rust firmware source,
and printable enclosure meshes. PCB fabrication review, a verified firmware
build, OTA, and deep-sleep wake are still open.

## Scope and decisions

- The station measures temperature, relative humidity, and atmospheric
  pressure. It should send JSON about once a minute over a roughly 1 km
  radio link. The receiving server is outside the project scope.
- The prototype uses a Pico 2 with Embassy, an RFM95W 868 MHz LoRa module,
  a BME280 breakout, and a Waveshare 2.13-inch monochrome V4 e-paper display.
  A sealed momentary button triggers a display refresh. The Pico's SWD port
  provides a wired debug and recovery path.
- A BQ24074 charger supplies the station from a protected 1S battery and
  an Adafruit 5366 Voltaic P126 panel. The enclosure has a clear display
  window, an external panel tray, and a blind M6 mounting socket.

## Results and verification

| Area | Deliverables | Status |
|---|---|---|
| PCB | [KiCad layout](hardware/pcb/carrier.kicad_pcb), [fabrication ZIP](hardware/pcb/carrier-fabrication.zip), [assembly and connector map](hardware/pcb/README.md), [schematic and wiring](hardware/schematic.md) | Routed 90 × 65 mm two-layer carrier for hand-assembled modules. All 17 nets passed a routing connectivity check, and the fabrication ZIP passed an archive integrity check. KiCad DRC and Gerber review are pending. |
| Firmware | [Board application](firmware/src/main.rs), [BME280 driver](firmware/src/sensor.rs), [scheduling and JSON](firmware/src/lib.rs) | Source covers forced-mode readings, minute LoRa transmissions, and button-triggered display updates. The radio enters sleep between packets and the MCU uses Embassy executor idle. The embedded build and hardware behavior remain unverified. |
| Enclosure | [OpenSCAD source](enclosure/station.scad), [body STL](enclosure/stl/body.stl), [lid STL](enclosure/stl/lid.stl) | The lid includes a tray for the 136 × 112 × 2.7 mm panel. Both exported meshes passed the closed-edge check. Print fit, cable routing, and water resistance are pending. |
| Ordering | [BoM](hardware/bom.csv), [supplier checklist](hardware/shopping.md) | Austrian and European supplier candidates identified. Part availability, pricing, and harness compatibility still need checking. |

On Arch Linux, open the board with `pcbnew hardware/pcb/carrier.kicad_pcb`
and the enclosure with `openscad enclosure/station.scad`. OpenSCAD previews
the model with **F5**. KiCad's Gerber Viewer opens the extracted fabrication
files.

## Open questions before proceeding

1. **PCB release.** Does KiCad DRC pass, and do the Gerbers and drill files
   agree with the board outline, footprints, and connector map? Confirm
   harness orientation and component fit before sending the ZIP to a fab.
2. **Firmware bring-up.** Does the ARM build link and boot on a Pico 2?
   Verify sensor readings, display orientation and refresh, button debounce,
   and packet reception with the selected modules.
3. **Deep sleep and OTA.** Which RP2350 sleep mode can wake on both a timer
   and the button while meeting the power budget? Define flash partitions,
   signed update delivery, and rollback behavior over the LoRa receive
   windows. Test interrupted updates and SWD recovery.
4. **Radio link.** What antenna placement and receiver setup give reliable
   coverage at the actual 1 km site? Verify packet airtime and applicable
   Austrian channel, power, and duty-cycle limits for the selected profile.
5. **Outdoor power and enclosure.** What winter autonomy and operating
   temperatures are required? Measure current and solar yield, confirm
   charging temperature protection and display refresh limits, and test
   panel retention, gasket compression, cable glands, and water ingress on
   a printed assembly.
