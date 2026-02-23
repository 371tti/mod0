use embedded_hal::{delay::DelayNs, digital::OutputPin};

pub struct Hd44780<RS, E, D4, D5, D6, D7> {
    rs: RS,
    e: E,
    d4: D4,
    d5: D5,
    d6: D6,
    d7: D7,
}

impl<RS, E, D4, D5, D6, D7> Hd44780<RS, E, D4, D5, D6, D7>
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
        }
    }

    pub fn init<D: DelayNs>(&mut self, delay: &mut D) {
        // 安全側
        let _ = self.rs.set_low();
        let _ = self.e.set_low();

        delay.delay_ms(2);

        // 8bit想定: 0x3 を3回
        self.write_nibble_raw(0x3, delay);
        delay.delay_ms(5);

        self.write_nibble_raw(0x3, delay);
        delay.delay_us(200);

        self.write_nibble_raw(0x3, delay);
        delay.delay_us(200);

        // 4bitへ
        self.write_nibble_raw(0x2, delay);
        delay.delay_us(200);

        // 以降通常コマンド
        self.command(0x28, delay); // function set
        self.command(0x08, delay); // display off
        self.clear(delay); // clear
        self.command(0x06, delay); // entry mode
        self.command(0x0C, delay); // display on
    }

    pub fn clear<D: DelayNs>(&mut self, delay: &mut D) {
        self.command(0x01, delay);
        delay.delay_ms(2);
    }

    /// カーソルをホームポジションに移動?
    pub fn home<D: DelayNs>(&mut self, delay: &mut D) {
        self.command(0x02, delay);
        delay.delay_ms(2);
    }

    pub fn command<D: DelayNs>(&mut self, cmd: u8, delay: &mut D) {
        let _ = self.rs.set_low();
        self.write_u8(cmd, delay);
        delay.delay_us(40);
    }

    pub fn write_byte<D: DelayNs>(&mut self, b: u8, delay: &mut D) {
        let _ = self.rs.set_high();
        self.write_u8(b, delay);
        delay.delay_us(40);
    }

    pub fn write_str<D: DelayNs>(&mut self, s: &str, delay: &mut D) {
        for &b in s.as_bytes() {
            self.write_byte(b, delay);
        }
    }

    pub fn set_cursor<D: DelayNs>(&mut self, col: u8, row: u8, delay: &mut D) {
        // 16x2の一般的なDDRAM割当: row0=0x00, row1=0x40
        let base = match row {
            0 => 0x00,
            1 => 0x40,
            _ => 0x00, // 必要なら拡張
        };
        self.command(0x80 | (base + col), delay);
    }

    fn write_u8<D: DelayNs>(&mut self, v: u8, delay: &mut D) {
        self.write_nibble((v >> 4) as u8, delay);
        self.write_nibble((v & 0x0F) as u8, delay);
    }

    fn write_nibble<D: DelayNs>(&mut self, n: u8, delay: &mut D) {
        self.set_data_pins(n);
        self.pulse_e(delay);
    }

    // init中に RS低固定で「ニブルだけ」投げたいので分離
    fn write_nibble_raw<D: DelayNs>(&mut self, n: u8, delay: &mut D) {
        let _ = self.rs.set_low();
        self.set_data_pins(n);
        self.pulse_e(delay);
    }

    fn set_data_pins(&mut self, n: u8) {
        // nのbit0..3 を D4..D7 に対応
        let _ = if (n & 0b0001) != 0 {
            self.d4.set_high()
        } else {
            self.d4.set_low()
        };
        let _ = if (n & 0b0010) != 0 {
            self.d5.set_high()
        } else {
            self.d5.set_low()
        };
        let _ = if (n & 0b0100) != 0 {
            self.d6.set_high()
        } else {
            self.d6.set_low()
        };
        let _ = if (n & 0b1000) != 0 {
            self.d7.set_high()
        } else {
            self.d7.set_low()
        };
    }

    /// 同期
    fn pulse_e<D: DelayNs>(&mut self, delay: &mut D) {
        let _ = self.e.set_low();
        delay.delay_us(1);
        let _ = self.e.set_high();
        delay.delay_us(1);
        let _ = self.e.set_low();
        delay.delay_us(1);
    }
}
