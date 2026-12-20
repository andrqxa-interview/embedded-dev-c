//! Кільцевий буфер байтів фіксованого розміру (тема 2, урок 4): сюди обробник переривання UART
//! складає прийняті байти, а основний цикл їх забирає. Без купи - як і належить прошивці.

pub const CAPACITY: usize = 8;

#[derive(Default)]
pub struct RingBuffer {
    data: [u8; CAPACITY],
    head: usize,  // куди писати наступний байт
    tail: usize,  // звідки читати наступний байт
    count: usize, // скільки байтів зараз у буфері
}

impl RingBuffer {
    pub fn new() -> Self {
        Self::default()
    }

    /// Додати байт. Буфер повний - false (байт НЕ записується, старі дані не затираються).
    pub fn push(&mut self, byte: u8) -> bool {
        if self.count == CAPACITY {
            return false;
        }
        self.data[self.head] = byte;
        self.head = (self.head + 1) % CAPACITY;
        self.count += 1;
        true
    }

    /// Забрати найстаріший байт. Буфер порожній - None.
    pub fn pop(&mut self) -> Option<u8> {
        if self.count == 0 {
            return None;
        }
        let byte = self.data[self.tail];
        self.tail = (self.tail + 1) % CAPACITY;
        self.count -= 1;
        Some(byte)
    }

    pub fn len(&self) -> usize {
        self.count
    }

    pub fn is_empty(&self) -> bool {
        self.count == 0
    }

    pub fn is_full(&self) -> bool {
        self.count == CAPACITY
    }
}
