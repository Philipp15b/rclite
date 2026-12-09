use std::{thread, time::Duration};

use rclite::Arc;

#[test]
fn simple() {
    let a = Arc::new(!0usize);
    drop(a);
}

#[test]
fn try_unwrap_transfers_owned_data() {
    let value = Arc::new(String::from("payload"));
    let other = value.clone();
    let value = Arc::try_unwrap(value).unwrap_err();
    drop(other);
    assert_eq!(Arc::try_unwrap(value).unwrap(), "payload");
}

#[test]
fn into_inner_transfers_owned_data_once() {
    let value = Arc::new(String::from("payload"));
    let other = value.clone();
    let worker = thread::spawn(move || Arc::into_inner(other));
    let here = Arc::into_inner(value);
    let there = worker.join().unwrap();
    assert_eq!(here.xor(there).as_deref(), Some("payload"));
}

#[cfg(miri)]
const THREAD_COUNT: usize = 2;
#[cfg(not(miri))]
const THREAD_COUNT: usize = 8;

#[test]
fn multithread() {
    let a = Arc::new(!0usize);
    for _ in 0..THREAD_COUNT {
        let a = a.clone();
        thread::spawn(move || {
            if *a != !0 {
                panic!("Whaaat, invalid somehow?")
            }
        });
    }
    std::thread::sleep(Duration::from_millis(100));
}

#[test]
fn multi_multithread() {
    let a = Arc::new(!0usize);
    for _ in 0..THREAD_COUNT {
        let a = a.clone();
        thread::spawn(move || {
            for _ in 0..THREAD_COUNT {
                let a = a.clone();
                thread::spawn(move || {
                    if *a != !0 {
                        panic!("Whaaat, invalid somehow?")
                    }
                });
            }
        });
    }
    std::thread::sleep(Duration::from_millis(100));
}
