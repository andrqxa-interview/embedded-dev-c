// Урок 18. Розв'язки вправ: async/await, Future, poll, кооперативні задачі.
// Збірка: rustc --edition 2024 exercises.rs && ./exercises

use std::cell::{Cell, RefCell};
use std::future::{Future, poll_fn};
use std::pin::{Pin, pin};
use std::task::{Context, Poll, Waker};

// ===== Готовий код: два крихітні виконавці і таймер (не змінюй) =====

// Виконати футуру до кінця; повертає результат і кількість опитувань (poll).
fn run_counting<F: Future>(fut: F) -> (F::Output, u32) {
    let mut fut = pin!(fut);
    let mut cx = Context::from_waker(Waker::noop());
    for polls in 1..=1000 {
        if let Poll::Ready(v) = fut.as_mut().poll(&mut cx) {
            return (v, polls);
        }
    }
    panic!("футура не завершилась за 1000 опитувань");
}

// Опитувати всі задачі по колу (один оберт = один тік), доки всі не завершаться.
fn run_all(mut tasks: Vec<Pin<Box<dyn Future<Output = ()> + '_>>>) {
    let mut cx = Context::from_waker(Waker::noop());
    for _ in 0..1000 {
        tasks.retain_mut(|t| t.as_mut().poll(&mut cx).is_pending());
        if tasks.is_empty() {
            return;
        }
    }
    panic!("задачі не завершились за 1000 тіків");
}

// Таймер: завершується після n "тіків" (опитувань з Pending).
struct Ticks(u32);

impl Future for Ticks {
    type Output = ();
    fn poll(mut self: Pin<&mut Self>, cx: &mut Context) -> Poll<()> {
        if self.0 == 0 {
            return Poll::Ready(());
        }
        self.0 -= 1;
        cx.waker().wake_by_ref();
        Poll::Pending
    }
}

async fn read_altitude(raw: u32) -> f32 {
    Ticks(1).await; // датчик відповідає за 1 тік
    raw as f32 / 10.0
}

// ===== Вправи =====

// Вправа 1 (★): середня висота за сирими значеннями: для кожного raw дочекайся read_altitude(raw).
// Порожній зріз - 0.0.
async fn average_alt(raws: &[u32]) -> f32 {
    if raws.is_empty() {
        return 0.0;
    }
    let mut sum = 0.0;
    for &raw in raws {
        sum += read_altitude(raw).await;
    }
    sum / raws.len() as f32
}

// Вправа 2 (★): передпольотна перевірка. Виклич check_baro і check_gps через .await і ?.
// Обидві пройшли - Ok("READY"); інакше - помилка першої, що не пройшла.
async fn check_baro(ok: bool) -> Result<(), &'static str> {
    Ticks(1).await;
    if ok { Ok(()) } else { Err("барометр") }
}

async fn check_gps(ok: bool) -> Result<(), &'static str> {
    Ticks(2).await;
    if ok { Ok(()) } else { Err("GPS") }
}

async fn preflight(baro_ok: bool, gps_ok: bool) -> Result<&'static str, &'static str> {
    check_baro(baro_ok).await?;
    check_gps(gps_ok).await?;
    Ok("READY")
}

// Вправа 3 (★★): футура "поступитися чергою". Перше опитування: попросити розбудити
// (cx.waker().wake_by_ref()) і повернути Pending. Друге: Ready(()).
struct YieldNow {
    yielded: bool,
}

fn yield_now() -> YieldNow {
    YieldNow { yielded: false }
}

impl Future for YieldNow {
    type Output = ();
    fn poll(mut self: Pin<&mut Self>, cx: &mut Context) -> Poll<()> {
        if self.yielded {
            return Poll::Ready(());
        }
        self.yielded = true;
        cx.waker().wake_by_ref();
        Poll::Pending
    }
}

// Вправа 4 (★★): кооперативні задачі. Додай у log рядки "{name}{i}" для i у 0..times,
// після кожного - yield_now().await, щоб інші задачі теж працювали.
// blink("A", 3) і blink("B", 2) разом мають дати A0 B0 A1 B1 A2.
async fn blink(name: &str, times: u32, log: &RefCell<Vec<String>>) {
    for i in 0..times {
        log.borrow_mut().push(format!("{name}{i}"));
        yield_now().await;
    }
}

// Вправа 5 (★★): дочекатися прапорця. Поки flag == false - Pending (і wake_by_ref), потім Ready.
// Підказка: poll_fn(|cx| { ... }).await
async fn wait_for(flag: &Cell<bool>) {
    poll_fn(|cx| {
        if flag.get() {
            Poll::Ready(())
        } else {
            cx.waker().wake_by_ref();
            Poll::Pending
        }
    })
    .await
}

// Вправа 6 (★★★): виконати дві футури ОДНОЧАСНО (по черзі опитуючи обидві), повернути обидва результати.
// Послідовно (a.await, потім b.await) - неправильно: це вдвічі довше.
async fn join2<A: Future, B: Future>(a: A, b: B) -> (A::Output, B::Output) {
    let mut a = pin!(a);
    let mut b = pin!(b);
    let (mut ra, mut rb) = (None, None);
    poll_fn(|cx| {
        if ra.is_none()
            && let Poll::Ready(v) = a.as_mut().poll(cx)
        {
            ra = Some(v);
        }
        if rb.is_none()
            && let Poll::Ready(v) = b.as_mut().poll(cx)
        {
            rb = Some(v);
        }
        if ra.is_some() && rb.is_some() {
            Poll::Ready((ra.take().unwrap(), rb.take().unwrap()))
        } else {
            Poll::Pending
        }
    })
    .await
}

// Вправа 7 (★★★): тайм-аут. Опитуй fut; якщо вона завершилась - Some(результат).
// Якщо після ticks опитувань з Pending вона ще не готова - None.
// with_timeout(Ticks(2), 5) -> Some(()), with_timeout(Ticks(10), 3) -> None.
async fn with_timeout<F: Future>(fut: F, ticks: u32) -> Option<F::Output> {
    let mut fut = pin!(fut);
    let mut left = ticks;
    poll_fn(|cx| match fut.as_mut().poll(cx) {
        Poll::Ready(v) => Poll::Ready(Some(v)),
        Poll::Pending if left == 0 => Poll::Ready(None),
        Poll::Pending => {
            left -= 1;
            Poll::Pending
        }
    })
    .await
}

fn main() {
    let mut failed = 0;
    let mut check = |ok: bool, name: &str| {
        if ok {
            println!("[OK]   {name}");
        } else {
            println!("[FAIL] {name}");
            failed += 1;
        }
    };

    let (avg, polls) = run_counting(average_alt(&[1200, 1250, 1300]));
    check(avg == 125.0, "average_alt([1200, 1250, 1300]) == 125.0");
    check(polls == 4, "average_alt: 3 датчики по 1 тіку = 4 опитування");
    check(run_counting(average_alt(&[])).0 == 0.0, "average_alt([]) == 0.0");

    check(run_counting(preflight(true, true)).0 == Ok("READY"), "preflight: усе гаразд");
    check(run_counting(preflight(false, true)) == (Err("барометр"), 2), "preflight: барометр, GPS не перевіряли");
    check(run_counting(preflight(true, false)).0 == Err("GPS"), "preflight: GPS");

    check(run_counting(yield_now()).1 == 2, "yield_now: рівно 2 опитування");

    let log = RefCell::new(Vec::new());
    run_all(vec![Box::pin(blink("A", 3, &log)), Box::pin(blink("B", 2, &log))]);
    check(*log.borrow() == ["A0", "B0", "A1", "B1", "A2"], "blink: задачі чергуються");

    let flag = Cell::new(false);
    let order = RefCell::new(Vec::new());
    run_all(vec![
        Box::pin(async {
            wait_for(&flag).await;
            order.borrow_mut().push("waiter");
        }),
        Box::pin(async {
            Ticks(3).await;
            order.borrow_mut().push("setter");
            flag.set(true);
        }),
    ]);
    check(*order.borrow() == ["setter", "waiter"], "wait_for: чекає, доки прапорець не встановлять");

    let ((a, b), polls) = run_counting(join2(async { Ticks(3).await; 'a' }, async { Ticks(3).await; 'b' }));
    check((a, b) == ('a', 'b'), "join2: обидва результати");
    check(polls == 4, "join2: одночасно - 4 опитування, а не 7");

    check(run_counting(with_timeout(Ticks(2), 5)).0 == Some(()), "with_timeout: встигла");
    check(run_counting(with_timeout(async { 7 }, 0)).0 == Some(7), "with_timeout: готова одразу");
    check(run_counting(with_timeout(Ticks(10), 3)) == (None, 4), "with_timeout: не встигла - None після 3 тіків");

    if failed == 0 {
        println!("\nУсе зроблено!");
    } else {
        println!("\nЩе є над чим попрацювати: {failed}");
        std::process::exit(1);
    }
}
