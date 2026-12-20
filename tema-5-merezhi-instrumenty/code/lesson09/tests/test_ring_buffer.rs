//! Урок 9. Модульні тести кільцевого буфера - готовий зразок, з якого варто списувати.
use lesson09::ring_buffer::{CAPACITY, RingBuffer};

// setUp із Unity не потрібен: кожен тест сам створює чистий буфер, а cargo запускає тести незалежно.
#[test]
fn new_buffer_is_empty() {
    let rb = RingBuffer::new();
    assert!(rb.is_empty());
    assert_eq!(rb.len(), 0);
}

#[test]
fn pop_from_empty_gives_none() {
    let mut rb = RingBuffer::new();
    assert_eq!(rb.pop(), None);
}

#[test]
fn bytes_come_out_in_fifo_order() {
    let mut rb = RingBuffer::new();
    rb.push(0xAA);
    rb.push(0x55);
    rb.push(0x18);
    assert_eq!(rb.pop(), Some(0xAA));
    assert_eq!(rb.pop(), Some(0x55));
    assert_eq!(rb.len(), 1);
}

#[test]
fn full_buffer_rejects_new_byte() {
    let mut rb = RingBuffer::new();
    for i in 0..CAPACITY as u8 {
        assert!(rb.push(i));
    }
    assert!(rb.is_full());
    assert!(!rb.push(0xFF));
    assert_eq!(rb.pop(), Some(0x00)); // найстаріший байт не затерто
}

// Граничний випадок: індекси head/tail проходять через кінець масиву і повертаються на початок.
#[test]
fn wraparound_keeps_order() {
    let mut rb = RingBuffer::new();
    for round in 0..3u8 {
        for i in 0..5 {
            rb.push(round * 10 + i);
        }
        for i in 0..5 {
            assert_eq!(rb.pop(), Some(round * 10 + i), "round {round}, byte {i}");
        }
    }
    assert!(rb.is_empty());
}
