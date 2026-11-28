use embassy_rp::{i2c::{Blocking, I2c}, peripherals::I2C0};
use embassy_time::Timer;
use weather_station::Reading;

pub async fn read(bus: &mut I2c<'_, I2C0, Blocking>) -> Option<Reading> {
    let address = 0x77u16;
    let mut id = [0];
    bus.blocking_write_read(address, &[0xd0], &mut id).ok()?;
    if id[0] != 0x60 {
        return None;
    }

    let mut calibration = [0; 26];
    let mut humidity = [0; 7];
    bus.blocking_write_read(address, &[0x88], &mut calibration).ok()?;
    bus.blocking_write_read(address, &[0xe1], &mut humidity).ok()?;
    bus.blocking_write(address, &[0xf2, 1]).ok()?;
    bus.blocking_write(address, &[0xf4, 0x25]).ok()?;
    Timer::after_millis(12).await;
    let mut sample = [0; 8];
    bus.blocking_write_read(address, &[0xf7], &mut sample).ok()?;

    let unsigned = |i: usize| u16::from_le_bytes([calibration[i], calibration[i+1]]) as f64;
    let signed = |i: usize| i16::from_le_bytes([calibration[i], calibration[i+1]]) as f64;
    let adc20 = |i: usize| {
        ((u32::from(sample[i]) << 12) | (u32::from(sample[i+1]) << 4)
            | (u32::from(sample[i+2]) >> 4)) as f64
    };

    let temperature = adc20(3);
    let delta = temperature / 131072.0 - unsigned(0) / 8192.0;
    let fine = (temperature / 16384.0 - unsigned(0) / 1024.0) * signed(2)
        + delta * delta * signed(4);
    let x = fine / 2.0 - 64000.0;
    let offset = ((x*x*signed(12)/32768.0) + x*signed(10)*2.0) / 4.0 + signed(8)*65536.0;
    let scale = (1.0 + (signed(16)*x*x/524288.0 + signed(14)*x)/524288.0) * unsigned(6);
    if scale == 0.0 {
        return None;
    }
    let mut pressure = (1048576.0 - adc20(0) - offset/4096.0) * 6250.0 / scale;
    pressure += (signed(22)*pressure*pressure/2147483648.0
        + pressure*signed(20)/32768.0 + signed(18)) / 16.0;

    let h2 = i16::from_le_bytes([humidity[0], humidity[1]]) as f64;
    let h4 = (i16::from(humidity[3] as i8)*16 + i16::from(humidity[4] & 15)) as f64;
    let h5 = (i16::from(humidity[5] as i8)*16 + i16::from(humidity[4] >> 4)) as f64;
    let h6 = humidity[6] as i8 as f64;
    let h = fine - 76800.0;
    let mut rh = (u16::from_be_bytes([sample[6], sample[7]]) as f64 - h4*64.0 - h5*h/16384.0)
        * (h2/65536.0 * (1.0 + h6*h/67108864.0 * (1.0 + humidity[2] as f64*h/67108864.0)));
    rh *= 1.0 - calibration[25] as f64*rh/524288.0;

    Some(Reading {
        temperature_c: (fine / 5120.0) as f32,
        humidity_pct: rh.clamp(0.0, 100.0) as f32,
        pressure_hpa: (pressure / 100.0) as f32,
    })
}
