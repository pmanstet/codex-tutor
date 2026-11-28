# Weather station carrier

The fabrication archive contains two copper layers, solder masks, a 90 × 65 mm
outline, and separate plated and non-plated drills. Specify 1.6 mm FR-4 with
1 oz copper. This is a bare carrier for hand assembly. The charger, radio
breakout, display and sensor connect with short harnesses. Mount the RF
breakout beside the carrier and bond the antenna pigtail at the RF breakout.

Open carrier.kicad_pcb in KiCad. Run DRC and inspect the archive in a Gerber
viewer before releasing it to fabrication. The archive has no silkscreen.
Use the connector map below to label the populated prototype.

| Location | Pins from pad 1 |
|---|---|
| J1 | Pico pins 1–20, USB at the pad 1 end |
| J2 | Pico pins 40–21, USB at the pad 1 end |
| J3 | 3V3, GND, SCK, MOSI, MISO, NSS, RESET, DIO0 |
| J4 | 3V3, GND, CLK, DIN, CS, DC, RST, BUSY |
| J5 | 3V3, GND, SDA, SCL |
| J6 | Charger LOAD+, LOAD− |
| J7 | Button signal, GND |
| D1 | Anode, cathode |
| C1, C2 | 3V3, GND |

On the carrier, pin numbers increase along +X for horizontal rows and +Y
for vertical rows in KiCad. Fit straight 2.54 mm headers. Bend the axial
DO-41 diode and resistors to the 7.62 mm pitch and select bulk capacitor
leads that can span the 2.54 mm pitch. Connect the debugger directly to
the Pico SWD port. PV and battery wiring terminate at the charger.
