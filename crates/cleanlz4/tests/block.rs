//! Block-decoder tests that cannot hang the test run: the decode happens on a
//! thread the test stops waiting for after `test.hang_seconds`.

use cleanlz4::Error;
use std::sync::mpsc;
use std::time::{Duration, Instant};

/// `test.hang_seconds`, read as a plain integer from `testdata/config.json`.
fn hang_seconds() -> u64 {
    let path = concat!(env!("CARGO_MANIFEST_DIR"), "/../../testdata/config.json");
    let text = std::fs::read_to_string(path).expect("testdata/config.json");
    let (_, after) = text
        .split_once("\"hang_seconds\"")
        .expect("test.hang_seconds is missing from testdata/config.json");
    let after = after
        .trim_start()
        .strip_prefix(':')
        .expect("test.hang_seconds has no colon")
        .trim_start();
    let digits: String = after.chars().take_while(char::is_ascii_digit).collect();
    let n: u64 = digits.parse().expect("test.hang_seconds has no digits");
    assert!(n > 0, "test.hang_seconds must be above zero");
    n
}

/// Decode `block` on a thread; fail by assertion when it does not return in time.
fn decode_with_limit(block: Vec<u8>) -> Result<Vec<u8>, Error> {
    let hang_seconds = hang_seconds();
    let (tx, rx) = mpsc::channel();
    // Never joined: a join would hang together with a decoder that never returns.
    std::thread::spawn(move || {
        let start = Instant::now();
        let result = cleanlz4::decompress_block(&block, 64);
        let _ = tx.send((result, start.elapsed()));
    });
    match rx.recv_timeout(Duration::from_secs(hang_seconds)) {
        Ok((result, took)) => {
            println!("decode returned in {} us", took.as_micros());
            result
        }
        Err(mpsc::RecvTimeoutError::Timeout) => {
            panic!("decompress_block did not return within {hang_seconds} s (test.hang_seconds)")
        }
        Err(mpsc::RecvTimeoutError::Disconnected) => panic!("the decode thread panicked"),
    }
}

/// One literal, a match of length 4 with the given offset bytes, then twelve
/// literals: every end-of-block condition holds and only the offset can be wrong.
fn block_with_offset(lo: u8, hi: u8) -> Vec<u8> {
    let mut b = vec![0x10, b'a', lo, hi, 0xC0];
    b.extend_from_slice(b"0123456789AB");
    b
}

#[test]
fn offset_zero_in_the_first_match_is_the_zero_offset_error() {
    assert_eq!(
        decode_with_limit(block_with_offset(0, 0)),
        Err(Error::ZeroOffset)
    );
}

#[test]
fn offset_one_in_the_same_block_decodes() {
    assert_eq!(
        decode_with_limit(block_with_offset(1, 0)),
        Ok(b"aaaaa0123456789AB".to_vec())
    );
}

#[test]
fn hang_seconds_is_read_from_the_config_file() {
    assert!(hang_seconds() > 0);
}
