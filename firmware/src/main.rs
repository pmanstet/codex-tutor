#![no_std]
#![no_main]

mod sensor;

use core::fmt::Write;
use embassy_rp::{
    gpio::{Input, Level, Output, Pull},
    i2c::{Blocking, Config as I2cConfig, I2c},
    peripherals::{I2C0, SPI1},
    spi::{Config as SpiConfig, Spi},
};
use embassy_time::{with_timeout, Duration, Timer};
use font8x8::{UnicodeFonts, BASIC_FONTS};
use panic_halt as _;
use weather_station::{Reading, Station};

struct Board {
    i2c: I2c<'static, I2C0, Blocking>,
    spi: Spi<'static, SPI1, Blocking>,
    radio: Output<'static>,
    radio_irq: Input<'static>,
    display: Output<'static>,
    display_reset: Output<'static>,
    display_dc: Output<'static>,
    display_busy: Input<'static>,
    button: Input<'static>,
}

impl Board {
    fn radio_write(&mut self, address: u8, value: u8) {
        self.radio.set_low();
        let _ = self.spi.blocking_write(&[address | 0x80, value]);
        self.radio.set_high();
    }

    fn epd(&mut self, command: u8, data: &[u8]) {
        self.display.set_low();
        self.display_dc.set_low();
        let _ = self.spi.blocking_write(&[command]);
        self.display_dc.set_high();
        let _ = self.spi.blocking_write(data);
        self.display.set_high();
    }

    async fn epd_ready(&mut self) -> bool {
        with_timeout(Duration::from_secs(5), self.display_busy.wait_for_low()).await.is_ok()
    }
}

impl Station for Board {
    async fn sample(&mut self) -> Option<Reading> {
        sensor::read(&mut self.i2c).await
    }

    async fn transmit(&mut self, payload: &[u8]) {
        self.radio_write(0x01, 0x81);
        self.radio_write(0x0d, 0);
        self.radio_write(0x22, payload.len() as u8);
        self.radio_write(0x12, 0xff);
        self.radio.set_low();
        let _ = self.spi.blocking_write(&[0x80]);
        let _ = self.spi.blocking_write(payload);
        self.radio.set_high();
        self.radio_write(0x01, 0x83);
        let _ = with_timeout(Duration::from_secs(1), self.radio_irq.wait_for_high()).await;
        self.radio_write(0x01, 0x80);
        self.radio_write(0x12, 0xff);
    }

    async fn show(&mut self, reading: Reading) {
        let mut text = heapless::String::<64>::new();
        let _ = write!(
            text, "TEMP {:.1} C\nRH {:.1} %\nPRESS {:.1} hPa",
            reading.temperature_c, reading.humidity_pct, reading.pressure_hpa
        );
        let mut frame = [0xff; 16 * 250];
        // Map landscape glyphs to the panel's portrait RAM.
        for (line, row) in text.lines().enumerate() {
            for (column, character) in row.chars().enumerate().take(29) {
                if let Some(glyph) = BASIC_FONTS.get(character) {
                    for (gy, bits) in glyph.iter().enumerate() {
                        for gx in 0..8 {
                            if *bits & (1 << gx) != 0 {
                                let x = 111 - line * 24 - gy;
                                let y = 8 + column * 8 + gx;
                                frame[y * 16 + x / 8] &= !(0x80 >> (x % 8));
                            }
                        }
                    }
                }
            }
        }

        self.display_reset.set_high();
        Timer::after_millis(20).await;
        self.display_reset.set_low();
        Timer::after_millis(2).await;
        self.display_reset.set_high();
        Timer::after_millis(20).await;
        if !self.epd_ready().await { return; }
        self.epd(0x12, &[]);
        if !self.epd_ready().await { return; }
        self.epd(0x01, &[249, 0, 0]);
        self.epd(0x11, &[3]);
        self.epd(0x44, &[0, 15]);
        self.epd(0x45, &[0, 0, 249, 0]);
        self.epd(0x3c, &[5]);
        self.epd(0x18, &[0x80]);
        self.epd(0x4e, &[0]);
        self.epd(0x4f, &[0, 0]);
        self.epd(0x24, &frame);
        self.epd(0x22, &[0xf7]);
        self.epd(0x20, &[]);
        Timer::after_millis(10).await;
        if self.epd_ready().await {
            self.epd(0x10, &[1]);
        }
    }

    async fn button_pressed(&mut self) {
        loop {
            self.button.wait_for_low().await;
            Timer::after_millis(25).await;
            if self.button.is_low() { return; }
        }
    }

    async fn button_released(&mut self) {
        loop {
            self.button.wait_for_high().await;
            Timer::after_millis(25).await;
            if self.button.is_high() { return; }
        }
    }
}

#[embassy_executor::main]
async fn main(_spawner: embassy_executor::Spawner) {
    let p = embassy_rp::init(Default::default());
    let mut spi = SpiConfig::default();
    spi.frequency = 2_000_000;
    let mut reset = Output::new(p.PIN_14, Level::Low);
    let mut board = Board {
        spi: Spi::new_blocking(p.SPI1, p.PIN_10, p.PIN_11, p.PIN_12, spi),
        i2c: I2c::new_blocking(p.I2C0, p.PIN_5, p.PIN_4, I2cConfig::default()),
        radio: Output::new(p.PIN_13, Level::High),
        radio_irq: Input::new(p.PIN_15, Pull::None),
        display: Output::new(p.PIN_16, Level::High),
        display_dc: Output::new(p.PIN_17, Level::Low),
        display_reset: Output::new(p.PIN_18, Level::High),
        display_busy: Input::new(p.PIN_19, Pull::None),
        button: Input::new(p.PIN_20, Pull::Up),
    };
    Timer::after_millis(2).await;
    reset.set_high();
    Timer::after_millis(10).await;
    // LoRa at 868.1 MHz, SF7, 125 kHz, CR 4/5, explicit header and CRC.
    board.radio_write(0x01, 0x00);
    board.radio_write(0x01, 0x80);
    for (address, value) in [
        (0x06, 0xd9), (0x07, 0x06), (0x08, 0x66), (0x09, 0x8c),
        (0x0e, 0), (0x1d, 0x72), (0x1e, 0x74), (0x20, 0),
        (0x21, 8), (0x26, 4), (0x39, 0x12), (0x40, 0x40),
    ] {
        board.radio_write(address, value);
    }
    weather_station::run(&mut board).await;
}
