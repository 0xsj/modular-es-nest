use super::{Clock, Fixed, System};
use std::time::{Duration, SystemTime, UNIX_EPOCH};

#[test]
fn fixed_preserves_instant_and_precision() {
    let at = UNIX_EPOCH + Duration::new(123456, 123456789);
    let fixed = Fixed::new(at);
    let clock: &dyn Clock = &fixed;
    for _ in 0..100 {
        assert_eq!(clock.now(), at);
    }
}
#[test]
fn independent_clocks() {
    let a = Fixed::new(UNIX_EPOCH + Duration::from_secs(1));
    let b = Fixed::new(UNIX_EPOCH + Duration::from_secs(2));
    let returned = a.now() + Duration::from_secs(100);
    assert_eq!(a.now(), UNIX_EPOCH + Duration::from_secs(1));
    assert_eq!(b.now(), UNIX_EPOCH + Duration::from_secs(2));
    assert_ne!(returned, a.now());
}
#[test]
fn before_epoch() {
    let at = UNIX_EPOCH - Duration::new(123456, 987654321);
    assert_eq!(Fixed::new(at).now(), at);
}
#[test]
fn system_clock_smoke() {
    let clock: &dyn Clock = &System;
    let _: SystemTime = clock.now();
    // Wall time can jump: no comparison with another live clock read.
}
#[test]
fn concurrent_fixed_reads() {
    let at = UNIX_EPOCH + Duration::new(123, 456);
    let fixed = Fixed::new(at);
    std::thread::scope(|scope| {
        for _ in 0..16 {
            let clock = &fixed;
            scope.spawn(move || {
                for _ in 0..100 {
                    assert_eq!(clock.now(), at);
                }
            });
        }
    });
}
#[test]
fn concrete_clocks_are_send_sync() {
    fn check<T: Send + Sync>() {}
    check::<Fixed>();
    check::<System>();
}
