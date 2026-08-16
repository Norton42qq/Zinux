//! Идентификаторы API-функций ядра (соответствует syscall_api_ids.h).
pub mod ids {
    pub const PRINT: u32 = 1;
    pub const PRINTLN: u32 = 2;
    pub const PRINT_CHAR: u32 = 3;
    pub const PRINT_INT: u32 = 4;
    pub const PRINT_HEX: u32 = 5;
    pub const SET_COLOR: u32 = 6;
    pub const READ_CHAR: u32 = 7;
    pub const READ_LINE: u32 = 8;
    pub const CLEAR_SCREEN: u32 = 9;
    pub const SET_CURSOR: u32 = 10;
    pub const GET_CURSOR: u32 = 11;
    pub const DELAY: u32 = 28;
    pub const HAS_KEY: u32 = 33;
    pub const GET_KEY: u32 = 34;
    pub const CLEAR_KEYS: u32 = 35;
}

/// Цвета 0x00RRGGBB (соответствует C-заголовку developmentfolder/zxe_api.h).
pub mod colors {
    pub const BLACK: u32 = 0x0000_0000;
    pub const BLUE: u32 = 0x0000_00AA;
    pub const GREEN: u32 = 0x0000_AA00;
    pub const CYAN: u32 = 0x0000_AAAA;
    pub const RED: u32 = 0x00AA_0000;
    pub const MAGENTA: u32 = 0x00AA_00AA;
    pub const BROWN: u32 = 0x00AA_5500;
    pub const LIGHT_GREY: u32 = 0x00AA_AAAA;
    pub const DARK_GREY: u32 = 0x0055_5555;
    pub const LIGHT_BLUE: u32 = 0x0055_55FF;
    pub const LIGHT_GREEN: u32 = 0x0055_FF55;
    pub const LIGHT_CYAN: u32 = 0x0055_FFFF;
    pub const LIGHT_RED: u32 = 0x00FF_5555;
    pub const LIGHT_MAGENTA: u32 = 0x00FF_55FF;
    pub const YELLOW: u32 = 0x00FF_FF55;
    pub const WHITE: u32 = 0x00FF_FFFF;
}

/// Очистка экрана (SYSCALL_API_CLEAR_SCREEN).
pub fn clear() {
    crate::syscall::api_call(ids::CLEAR_SCREEN, &[]);
}

/// Печать строки (SYSCALL_API_PRINT).
///
/// Каждый вызов — одна syscall-операция: строка копируется в NUL-терминированный
/// стековый буфер (ядро читает до 1024 байт в поисках `\0`). Строки длиннее
/// 1023 байт обрезаются.
pub fn print(s: &str) {
    let bytes = s.as_bytes();
    let n = if bytes.len() > 1023 { 1023 } else { bytes.len() };
    let mut buf = [0u8; 1024];
    buf[..n].copy_from_slice(&bytes[..n]);
    buf[n] = 0;
    crate::syscall::api_call(ids::PRINT, &[buf.as_ptr() as u32]);
}

/// Печать строки с переводом строки (SYSCALL_API_PRINTLN).
pub fn println(s: &str) {
    let bytes = s.as_bytes();
    let n = if bytes.len() > 1022 { 1022 } else { bytes.len() };
    let mut buf = [0u8; 1024];
    buf[..n].copy_from_slice(&bytes[..n]);
    buf[n] = b'\n';
    buf[n + 1] = 0;
    crate::syscall::api_call(ids::PRINTLN, &[buf.as_ptr() as u32]);
}

/// Вывод одного символа (SYSCALL_API_PRINT_CHAR).
pub fn print_char(c: u8) {
    crate::syscall::api_call(ids::PRINT_CHAR, &[c as u32]);
}

/// Печать целого числа (SYSCALL_API_PRINT_INT).
pub fn print_int(v: i32) {
    crate::syscall::api_call(ids::PRINT_INT, &[v as u32]);
}

/// Печать числа в hex (SYSCALL_API_PRINT_HEX).
pub fn print_hex(v: u32) {
    crate::syscall::api_call(ids::PRINT_HEX, &[v]);
}

/// Установка цветов текста/фона 0x00RRGGBB (SYSCALL_API_SET_COLOR).
pub fn color(fg: u32, bg: u32) {
    crate::syscall::api_call(ids::SET_COLOR, &[fg, bg]);
}

/// Блокирующее ожидание нажатия клавиши (HAS_KEY + GET_KEY).
pub fn waitkey() -> u8 {
    loop {
        if has_key() != 0 {
            return get_key();
        }
    }
}

/// Есть ли нажатая клавиша в буфере (SYSCALL_API_HAS_KEY, не блокирует).
pub fn has_key() -> u32 {
    crate::syscall::api_call(ids::HAS_KEY, &[])
}

/// Извлечение клавиши из буфера (SYSCALL_API_GET_KEY, не блокирует).
/// Возвращает 0, если клавиш нет.
pub fn get_key() -> u8 {
    crate::syscall::api_call(ids::GET_KEY, &[]) as u8
}

/// Очистка буфера клавиатуры (SYSCALL_API_CLEAR_KEYS).
pub fn clear_keys() {
    crate::syscall::api_call(ids::CLEAR_KEYS, &[]);
}

/// Установка позиции курсора (SYSCALL_API_SET_CURSOR).
pub fn set_cursor(x: u32, y: u32) {
    crate::syscall::api_call(ids::SET_CURSOR, &[x, y]);
}

/// Задержка в миллисекундах (SYSCALL_API_DELAY).
pub fn delay(ms: u32) {
    crate::syscall::api_call(ids::DELAY, &[ms]);
}