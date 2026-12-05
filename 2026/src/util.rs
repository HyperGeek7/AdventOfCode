use std::time::Instant;

pub fn time_function<T>(f: impl FnOnce() -> T) -> (T, f64) {
    let now = Instant::now();
    let result = f();
    let time = now.elapsed().as_secs_f64();

    (result, time)
}