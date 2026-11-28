#![no_std]

use core::fmt::Write;
use embassy_time::{with_timeout, Duration, Instant};
use heapless::String;

#[derive(Clone, Copy)]
pub struct Reading {
    pub temperature_c: f32,
    pub humidity_pct: f32,
    pub pressure_hpa: f32,
}

impl Reading {
    pub fn json(self) -> Option<String<96>> {
        if !self.temperature_c.is_finite()
            || !self.humidity_pct.is_finite()
            || !self.pressure_hpa.is_finite()
        {
            return None;
        }
        let mut json = String::new();
        write!(
            json,
            "{{\"t_c\":{:.2},\"rh_pct\":{:.2},\"p_hpa\":{:.2}}}",
            self.temperature_c, self.humidity_pct, self.pressure_hpa
        ).ok()?;
        Some(json)
    }
}

/// Board implementation supplies power management and cancellation-safe button input.
#[allow(async_fn_in_trait)]
pub trait Station {
    async fn sample(&mut self) -> Option<Reading>;
    async fn transmit(&mut self, payload: &[u8]);
    async fn show(&mut self, reading: Reading);
    async fn button_pressed(&mut self);
    async fn button_released(&mut self);
}

pub async fn run(board: &mut impl Station) -> ! {
    let period = Duration::from_secs(60);
    let mut next = Instant::now();
    let mut awaiting_release = false;
    loop {
        if Instant::now() >= next {
            next = Instant::now() + period;
            if let Some(json) = board.sample().await.and_then(Reading::json) {
                board.transmit(json.as_bytes()).await;
            }
        }
        let remaining = next.saturating_duration_since(Instant::now());
        if awaiting_release {
            if with_timeout(remaining, board.button_released()).await.is_ok() {
                awaiting_release = false;
            }
        } else if with_timeout(remaining, board.button_pressed()).await.is_ok() {
            awaiting_release = true;
            if let Some(reading) = board.sample().await {
                board.show(reading).await;
            }
        }
    }
}
