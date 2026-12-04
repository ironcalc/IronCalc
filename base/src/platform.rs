//! Without `std` there is no clock and no entropy source: the embedder
//! provides them here. Both are optional, the defaults are documented below.

use core::sync::atomic::{AtomicU32, AtomicUsize, Ordering};

static CLOCK: AtomicUsize = AtomicUsize::new(0);
static RANDOM: AtomicUsize = AtomicUsize::new(0);
static RANDOM_STATE: AtomicU32 = AtomicU32::new(0x9E37_79B9);

/// Sets the function that returns the number of milliseconds since
/// January 1, 1970 (UTC). Used by `NOW`, `TODAY`, ...
/// Until it is set the time is January 1, 1970.
pub fn set_clock(clock: fn() -> i64) {
    CLOCK.store(clock as usize, Ordering::Relaxed);
}

/// Sets the function that returns a random number in `[0, 1)`.
/// Used by `RAND`, `RANDBETWEEN`, ...
/// Until it is set a fixed-seed pseudo random generator is used.
pub fn set_random(random: fn() -> f64) {
    RANDOM.store(random as usize, Ordering::Relaxed);
}

pub(crate) fn milliseconds_since_epoch() -> i64 {
    let clock = CLOCK.load(Ordering::Relaxed);
    if clock == 0 {
        return 0;
    }
    // SAFETY: the only non zero value ever stored is a `fn() -> i64`
    let clock: fn() -> i64 = unsafe { core::mem::transmute(clock) };
    clock()
}

fn xorshift32() -> u32 {
    let mut x = RANDOM_STATE.load(Ordering::Relaxed);
    x ^= x << 13;
    x ^= x >> 17;
    x ^= x << 5;
    RANDOM_STATE.store(x, Ordering::Relaxed);
    x
}

pub(crate) fn random() -> f64 {
    let random = RANDOM.load(Ordering::Relaxed);
    if random == 0 {
        // 53 random bits
        let high = (xorshift32() >> 5) as f64;
        let low = (xorshift32() >> 6) as f64;
        return (high * 67108864.0 + low) / 9007199254740992.0;
    }
    // SAFETY: the only non zero value ever stored is a `fn() -> f64`
    let random: fn() -> f64 = unsafe { core::mem::transmute(random) };
    random()
}
