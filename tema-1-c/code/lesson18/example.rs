// Урок 18. async/await: Future, poll, виконавець (executor), кооперативні задачі.
// Без зовнішніх крейтів: крихітний виконавець написано тут же, щоб було видно, як це працює.
// Збірка: rustc --edition 2024 example.rs && ./example

use std::cell::Cell;
use std::future::{Future, poll_fn};
use std::pin::{Pin, pin};
use std::sync::Arc;
use std::task::{Context, Poll, Wake, Waker};
use std::thread::{self, Thread};

// ---------- Виконавець 1: block_on - виконати одну футуру до кінця ----------
struct ThreadWaker(Thread);

impl Wake for ThreadWaker {
    fn wake(self: Arc<Self>) {
        self.0.unpark(); // розбудити потік, що чекає в park()
    }
}

fn block_on<F: Future>(fut: F) -> F::Output {
    let mut fut = pin!(fut);
    let waker = Waker::from(Arc::new(ThreadWaker(thread::current())));
    let mut cx = Context::from_waker(&waker);
    loop {
        match fut.as_mut().poll(&mut cx) {
            Poll::Ready(v) => return v,
            Poll::Pending => thread::park(), // спати, доки хтось не викличе wake
        }
    }
}

// ---------- Виконавець 2: по колу, як у прошивці; один "оберт" = один тік таймера ----------
type Task<'a> = Pin<Box<dyn Future<Output = ()> + 'a>>;

fn run_all(mut tasks: Vec<Task>) {
    let mut cx = Context::from_waker(Waker::noop()); // ми й так опитуємо всіх щотіку
    let mut tick = 0;
    while !tasks.is_empty() {
        println!("--- тік {tick}");
        tasks.retain_mut(|t| t.as_mut().poll(&mut cx).is_pending());
        tick += 1;
    }
}

// ---------- Власна футура: "таймер" на N тіків ----------
struct Ticks {
    left: u32,
}

impl Future for Ticks {
    type Output = ();
    fn poll(mut self: Pin<&mut Self>, cx: &mut Context) -> Poll<()> {
        if self.left == 0 {
            Poll::Ready(())
        } else {
            self.left -= 1;
            cx.waker().wake_by_ref(); // "опитай мене ще раз"
            Poll::Pending
        }
    }
}

fn delay_ticks(n: u32) -> Ticks {
    Ticks { left: n }
}

// ---------- async fn ----------
async fn read_baro() -> f32 {
    delay_ticks(2).await; // імітація: чекаємо готовності датчика
    1013.2
}

async fn read_gps() -> Result<(f64, f64), &'static str> {
    delay_ticks(1).await;
    Ok((50.4501, 30.5234))
}

async fn preflight() -> Result<String, &'static str> {
    let p = read_baro().await;
    let (lat, lon) = read_gps().await?; // ? працює і в async
    Ok(format!("тиск {p} гПа, позиція {lat}, {lon}"))
}

// дві задачі, що працюють "одночасно" на одному потоці
async fn imu_task(reads: &Cell<u32>) {
    for _ in 0..4 {
        reads.set(reads.get() + 1);
        println!("  imu: читання #{}", reads.get());
        delay_ticks(1).await;
    }
}

async fn telemetry_task(reads: &Cell<u32>) {
    for _ in 0..2 {
        println!("  telemetry: відправлено, imu встиг {} читань", reads.get());
        delay_ticks(3).await;
    }
}

// join: опитувати дві футури по черзі, доки обидві не завершаться
async fn join2<A: Future, B: Future>(a: A, b: B) -> (A::Output, B::Output) {
    let (mut a, mut b) = (pin!(a), pin!(b));
    let (mut ra, mut rb) = (None, None);
    poll_fn(|cx| {
        if ra.is_none() {
            if let Poll::Ready(v) = a.as_mut().poll(cx) {
                ra = Some(v);
            }
        }
        if rb.is_none() {
            if let Poll::Ready(v) = b.as_mut().poll(cx) {
                rb = Some(v);
            }
        }
        if ra.is_some() && rb.is_some() {
            Poll::Ready((ra.take().unwrap(), rb.take().unwrap()))
        } else {
            Poll::Pending
        }
    })
    .await
}

fn main() {
    println!("=== Футура ледача ===");
    let fut = preflight(); // тут НІЧОГО не виконалось
    println!("футуру створено, запускаємо...");
    println!("{:?}", block_on(fut));

    println!("=== join2: обидва датчики паралельно ===");
    let (p, g) = block_on(join2(read_baro(), read_gps()));
    println!("барометр {p}, GPS {g:?}");

    println!("=== Дві задачі на одному потоці ===");
    let reads = Cell::new(0);
    run_all(vec![Box::pin(imu_task(&reads)), Box::pin(telemetry_task(&reads))]);
    println!("усі задачі завершено");
}
