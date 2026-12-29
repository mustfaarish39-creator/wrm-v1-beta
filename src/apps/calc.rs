//! Scientific Calculator & Timers helper (reuses safe inline math parser + unit converter).

use crate::shell::launcher::eval_inline_math;

pub fn evaluate(expr: &str) -> Option<String> {
    eval_inline_math(expr)
}

pub fn mb_to_gb(mb: f64) -> f64 {
    mb / 1024.0
}

pub fn c_to_f(c: f64) -> f64 {
    (c * 9.0 / 5.0) + 32.0
}
