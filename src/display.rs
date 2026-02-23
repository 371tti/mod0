use crate::driver::hd44780::Hd44780;
use embedded_hal::delay::DelayNs;

pub const LCD_WIDTH: usize = 16;
pub const LCD_HEIGHT: usize = 2;
pub const BUFFER_LINE_NUM: usize = 64;

pub struct Display<RS, E, D4, D5, D6, D7> {
    hd44780: Hd44780<RS, E, D4, D5, D6, D7>,
    cursor_pos: (u8, u8),

    // 固定長リングバッファ
    buffer: [[u8; LCD_WIDTH]; BUFFER_LINE_NUM],
    head: usize,        // 次に書く位置
    display_pos: usize, // head基準の表示オフセット
}

impl<RS, E, D4, D5, D6, D7> Display<RS, E, D4, D5, D6, D7>
where
    RS: embedded_hal::digital::OutputPin,
    E: embedded_hal::digital::OutputPin,
    D4: embedded_hal::digital::OutputPin,
    D5: embedded_hal::digital::OutputPin,
    D6: embedded_hal::digital::OutputPin,
    D7: embedded_hal::digital::OutputPin,
{
    pub fn new(driver: Hd44780<RS, E, D4, D5, D6, D7>) -> Self {
        Self {
            hd44780: driver,
            cursor_pos: (0, 0),
            buffer: [[b' '; LCD_WIDTH]; BUFFER_LINE_NUM],
            head: 0,
            display_pos: 0,
        }
    }

    /// バッファへ1行追加
    pub fn println<D: DelayNs>(&mut self, s: &str, delay: &mut D) {
        let line = &mut self.buffer[self.head];

        // 空白クリア
        for c in line.iter_mut() {
            *c = b' ';
        }

        for (i, c) in s.bytes().take(LCD_WIDTH).enumerate() {
            line[i] = c;
        }

        self.head = (self.head + 1) % BUFFER_LINE_NUM;
        self.display_pos = 0; // 最新を表示

        self.flush(delay);
    }

    /// 最終行を書き換える
    pub fn print<D: DelayNs>(&mut self, s: &str, delay: &mut D) {
        let last = if self.head == 0 {
            BUFFER_LINE_NUM - 1
        } else {
            self.head - 1
        };

        let line = &mut self.buffer[last];

        for c in line.iter_mut() {
            *c = b' ';
        }

        for (i, c) in s.bytes().take(LCD_WIDTH).enumerate() {
            line[i] = c;
        }

        self.flush(delay);
    }

    /// 表示スクロール
    pub fn set_display_pos(&mut self, n: i8) {
        let new_pos = (self.display_pos as i32 + n as i32)
            .rem_euclid(BUFFER_LINE_NUM as i32) as usize;
        self.display_pos = new_pos;
    }

    /// LCDへ描画
    pub fn flush<D: DelayNs>(&mut self, delay: &mut D) {
        // 表示の基準は head から遡る
        let base = (self.head + BUFFER_LINE_NUM - 1 - self.display_pos)
            % BUFFER_LINE_NUM;

        for y in 0..LCD_HEIGHT {
            let index =
                (base + BUFFER_LINE_NUM - (LCD_HEIGHT - 1 - y))
                    % BUFFER_LINE_NUM;

            self.hd44780.set_cursor(0, y as u8, delay);

            let line = &self.buffer[index];
            for &c in line.iter() {
                self.hd44780.write_byte(c, delay);
            }
        }
    }
}