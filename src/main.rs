//! Blinks the LED on a Pico board
//!
//! This will blink an LED attached to GP25, which is the pin the Pico uses for the on-board LED.
#![no_std]
#![no_main]

pub mod display;
pub mod hd44780;

use bsp::entry;
use defmt::*;
use defmt_rtt as _;
use embedded_hal::{delay::DelayNs, digital::OutputPin};
use panic_probe as _;

// Provide an alias for our BSP so we can switch targets quickly.
// Uncomment the BSP you included in Cargo.toml, the rest of the code does not need to change.
use rp_pico::{self as bsp, hal::Timer};
// use sparkfun_pro_micro_rp2040 as bsp;

use bsp::hal::{clocks::init_clocks_and_plls, pac, sio::Sio, watchdog::Watchdog};

use crate::{display::Display, hd44780::Hd44780};

#[entry]
fn main() -> ! {
    info!("Program start");
    let mut pac = pac::Peripherals::take().unwrap();
    let _core = pac::CorePeripherals::take().unwrap();
    let mut watchdog = Watchdog::new(pac.WATCHDOG);
    let sio = Sio::new(pac.SIO);

    // External high-speed crystal on the pico board is 12Mhz
    let external_xtal_freq_hz = 12_000_000u32;
    let clocks = init_clocks_and_plls(
        external_xtal_freq_hz,
        pac.XOSC,
        pac.CLOCKS,
        pac.PLL_SYS,
        pac.PLL_USB,
        &mut pac.RESETS,
        &mut watchdog,
    )
    .ok()
    .unwrap();

    let pins = bsp::Pins::new(
        pac.IO_BANK0,
        pac.PADS_BANK0,
        sio.gpio_bank0,
        &mut pac.RESETS,
    );

    let timer = Timer::new(pac.TIMER, &mut pac.RESETS, &clocks);
    let mut delay = timer;

    let rs = pins.gpio2.into_push_pull_output();
    let e = pins.gpio3.into_push_pull_output();
    let d4 = pins.gpio4.into_push_pull_output();
    let d5 = pins.gpio5.into_push_pull_output();
    let d6 = pins.gpio6.into_push_pull_output();
    let d7 = pins.gpio7.into_push_pull_output();

    let mut lcd = Hd44780::new(rs, e, d4, d5, d6, d7);
    lcd.init(&mut delay);

    lcd.clear(&mut delay);
    let mut display = Display::new(lcd);
    display.println("HELLO WORLD", &mut delay);

    let mut buffer = [' ' as u8; 16];
    let mut counter = 0u32;
    loop {
        let s = i32_to_str(counter as i32, &mut buffer);
        display.println(s, &mut delay);
        counter += 1;
    }
}

pub fn i32_to_str(n: i32, buf: &mut [u8]) -> &str {
    if n < 0 {
        buf[0] = b'-';
        let s = u32_to_str((-n) as u32, &mut buf[1..]);
        let len = s.len() + 1;
        core::str::from_utf8(&buf[..len]).unwrap()
    } else {
        u32_to_str(n as u32, buf)
    }
}

pub fn u32_to_str(mut n: u32, buf: &mut [u8]) -> &str {
    // bufは十分な長さを確保（最大10桁）
    let mut i = buf.len();

    if n == 0 {
        buf[buf.len() - 1] = b'0';
        return core::str::from_utf8(&buf[buf.len() - 1..]).unwrap();
    }

    while n > 0 {
        let digit = (n % 10) as u8;
        n /= 10;

        i -= 1;
        buf[i] = b'0' + digit;
    }

    core::str::from_utf8(&buf[i..]).unwrap()
}
