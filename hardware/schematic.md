# Carrier schematic

Use the pin-level connection schedule as the wiring authority. Grounds are
common, and the sensor and panel cables exit through separate glands.

```mermaid
flowchart LR
    PV[6 V panel] -->|DC input| CH[BQ24074 charger]
    BAT[Protected 1S pack] <-->|BAT| CH
    CH -->|LOAD plus| D[1N5817 diode]
    D -->|VSYS pin 39| MCU[Pico 2]
    MCU -->|3V3 pin 36| V[3.3 V rail]
    V --> RF[RFM95W]
    V --> S[BME280 breakout]
    V --> E[Waveshare V4]
    V -->|100k pull-up| BTN[GP20 button node]
    BTN -->|Momentary switch| G[Common ground]
    MCU <-->|I2C GP4 and GP5| S
    MCU <-->|SPI GP10 to GP12 and control GP13 to GP15| RF
    MCU -->|Shared SPI GP10 and GP11 and control GP16 to GP18| E
    E -->|BUSY GP19| MCU
    BTN --> MCU
    RF -->|50 ohm| ANT[868 MHz antenna]
    MCU <-->|SWDIO and SWCLK| SWD[Debug header]
```

Fit one 10 kΩ pull-up on each SPI chip select and fit the 100 µF and
100 nF bypass capacitors across the radio supply. Use the I²C pull-ups
on the specified BME280 breakout.
