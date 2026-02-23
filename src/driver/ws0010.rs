//! WS0010 100x16 Graphic Mode (4-bit 6800 write-only) driver
//! RS, E, D4..D7 のみ。R/W は未使用（固定でWrite）。
//!
//! - FB: 100x16dot = 200 bytes (2 pages * 100 columns)
//! - page: 0 = y=0..7, page: 1 = y=8..15
//! - GXA: Set DDRAM addr command: 0x80 | x
//! - GYA: Set CGRAM addr command: 0x40 | page   (page is CGA0: 0 or 1)
//! - Mode/Power: 0x13 | (gc<<3) | (pwr<<2)

use embedded_hal::delay::DelayNs;
use embedded_hal::digital::OutputPin;

pub const WS0010_W: usize = 100;
pub const WS0010_H: usize = 16;
pub const WS0010_FB_SIZE: usize = WS0010_W * (WS0010_H / 8); // 200
pub const WS0010_WAKEUP_DELAY_MS: u32 = 500;
pub const WS0010_SHORT_DELAY_US: u32 = 40;

pub struct Ws0010Graphic4Bit<RS, E, D4, D5, D6, D7> {
    rs: RS,
    e: E,
    d4: D4,
    d5: D5,
    d6: D6,
    d7: D7,
    /// 縦に8dotが100列あるのが2ページ を1dでもつ
    /// | <- 100 columns -> |
    /// | <- 100 columns -> |
    fb: [u8; WS0010_FB_SIZE],
}

impl<RS, E, D4, D5, D6, D7> Ws0010Graphic4Bit<RS, E, D4, D5, D6, D7>
where
    RS: OutputPin,
    E: OutputPin,
    D4: OutputPin,
    D5: OutputPin,
    D6: OutputPin,
    D7: OutputPin,
{
    pub fn new(rs: RS, e: E, d4: D4, d5: D5, d6: D6, d7: D7) -> Self {
        Self {
            rs,
            e,
            d4,
            d5,
            d6,
            d7,
            fb: [0u8; WS0010_FB_SIZE],
        }
    }

    pub fn framebuffer(&self) -> &[u8; WS0010_FB_SIZE] {
        &self.fb
    }
    pub fn framebuffer_mut(&mut self) -> &mut [u8; WS0010_FB_SIZE] {
        &mut self.fb
    }

    /// 4-bit 初期化
    /// その後、内部電源ON + Graphic mode へ切替。
    pub fn init_graphic<D: DelayNs>(&mut self, delay: &mut D) {
        delay.delay_ms(WS0010_WAKEUP_DELAY_MS);

        // 8bit initをおわらせて4bitモードに落とす
        self.write_nibble(false, 0x2, delay);
        delay.delay_ms(5);
        self.write_nibble(false, 0x2, delay);
        delay.delay_us(150);
        self.write_nibble(false, 0x2, delay);
        delay.delay_us(150);

        // Function Set: DL=0(4bit), N=1(2line), F=0(5x8), FT1/FT0=00
        // 0b0010 DL N F FT1 FT0 -> base 0x20 | (N<<3) | (F<<2) | (FT1<<1) | FT0
        self.cmd(0x20 | (1 << 3) | (0 << 2) | 0x00, delay); // 0x28
        delay.delay_us(WS0010_SHORT_DELAY_US);

        // Display OFF (D=0,C=0,B=0): 0x08
        self.cmd(0x08, delay);
        delay.delay_us(WS0010_SHORT_DELAY_US);

        // Clear Display: 0x01 (this one is slow)
        self.cmd(0x01, delay);
        delay.delay_ms(2);

        // Entry Mode Set: 0x04 | (I/D<<1) | S
        // I/D=1 (increment), S=0
        self.cmd(0x06, delay);
        delay.delay_us(WS0010_SHORT_DELAY_US);

        // --- Internal power ON + Graphic mode select: 0x13 | (G/C<<3) | (PWR<<2)
        // G/C=1 (graphic), PWR=1 (internal DCDC ON) => 0x1F
        self.cmd(0x1F, delay);
        delay.delay_ms(10); // internal power settle (BF busy around init)

        // Display ON (D=1,C=0,B=0): 0x0C
        self.cmd(0x0C, delay);
        delay.delay_us(WS0010_SHORT_DELAY_US);

        // FB clear & flush
        self.fb.fill(0);
        self.flush(delay);

        // no error
    }

    /// FBをflush
    pub fn flush<D: DelayNs>(&mut self, delay: &mut D) {
        for page in 0..2u8 {
            self.set_gy(page, delay);
            self.set_gx(0, delay);
            let base = (page as usize) * WS0010_W;
            for x in 0..WS0010_W {
                self.data(self.fb[base + x], delay);
            }
        }
        // no error
    }

    /// 1ピクセル操作
    pub fn set_pixel(&mut self, x: u8, y: u8, on: bool) {
        if x as usize >= WS0010_W || y as usize >= WS0010_H {
            return;
        }
        let page = (y / 8) as usize; // 0..1
        let bit = (y % 8) as u8; // 0..7
        let idx = page * WS0010_W + (x as usize);
        let mask = 1u8 << bit;
        if on {
            self.fb[idx] |= mask;
        } else {
            self.fb[idx] &= !mask;
        }
        // no error
    }

    pub fn clear_fb(&mut self) {
        self.fb.fill(0);
    }

    /// 画面全体を即クリア
    pub fn clear<D: DelayNs>(&mut self, delay: &mut D) {
        self.clear_fb();
        self.flush(delay)
    }
    /// GXA: Set DDRAM address (DB7=1, ADD6..0) => 0x80 | x
    pub fn set_gx<D: DelayNs>(&mut self, x: u8, delay: &mut D) {
        if x as usize >= WS0010_W {
            return;
        }
        self.cmd(0x80 | (x & 0x7F), delay);
        delay.delay_us(WS0010_SHORT_DELAY_US);
        // no error
    }

    /// GYA: Set CGRAM address instructionを流用。GYA = 0b0100_000CGA0 => 0x40 | page
    pub fn set_gy<D: DelayNs>(&mut self, page: u8, delay: &mut D) {
        if page > 1 {
            return;
        }
        self.cmd(0x40 | (page & 0x01), delay);
        delay.delay_us(WS0010_SHORT_DELAY_US);
        // no error
    }

    /// Graphic/Character + internal power select: 0x13 | (gc<<3) | (pwr<<2)
    pub fn set_mode_power<D: DelayNs>(
        &mut self,
        graphic: bool,
        internal_power: bool,
        delay: &mut D,
    ) {
        let gc = if graphic { 1u8 } else { 0u8 };
        let pwr = if internal_power { 1u8 } else { 0u8 };
        let cmd = 0x13 | (gc << 3) | (pwr << 2);
        self.cmd(cmd, delay);
        delay.delay_ms(10);
        // no error
    }

    fn cmd<D: DelayNs>(&mut self, byte: u8, delay: &mut D) {
        self.write_byte(false, byte, delay);
    }
    fn data<D: DelayNs>(&mut self, byte: u8, delay: &mut D) {
        self.write_byte(true, byte, delay);
    }

    fn write_byte<D: DelayNs>(&mut self, rs_data: bool, byte: u8, delay: &mut D) {
        // high nibble then low nibble
        self.write_nibble(rs_data, (byte >> 4) & 0x0F, delay);
        self.write_nibble(rs_data, byte & 0x0F, delay);
        // no error
    }

    fn write_nibble<D: DelayNs>(&mut self, rs_data: bool, nib: u8, delay: &mut D) {
        // RS
        if rs_data {
            self.rs.set_high().unwrap();
        } else {
            self.rs.set_low().unwrap();
        }

        // DB4..DB7
        self.set_data_lines(nib);

        // E pulse (6800 write)
        self.e.set_high().unwrap();
        delay.delay_us(1);
        self.e.set_low().unwrap();
        delay.delay_us(1);

        // no error
    }

    fn set_data_lines(&mut self, nib: u8) {
        // nib: b3 b2 b1 b0 -> D7 D6 D5 D4
        if (nib & 0b0001) != 0 {
            self.d4.set_high().unwrap();
        } else {
            self.d4.set_low().unwrap();
        }
        if (nib & 0b0010) != 0 {
            self.d5.set_high().unwrap();
        } else {
            self.d5.set_low().unwrap();
        }
        if (nib & 0b0100) != 0 {
            self.d6.set_high().unwrap();
        } else {
            self.d6.set_low().unwrap();
        }
        if (nib & 0b1000) != 0 {
            self.d7.set_high().unwrap();
        } else {
            self.d7.set_low().unwrap();
        }
        // no error
    }
}
