use std::io::Cursor;

use super::{q16, u24};
use crate::tape::Read;
use crate::value::Write;

#[test]
fn q16_from() {
    let cases: Vec<(i16, f32)> = vec![
        (0x7fff, 1.999939),
        (0x7000, 1.75),
        (0x0001, 0.000061),
        (0x0000, 0.0),
        (-0x0001, -0.000061),
        (-0x8000, -2.0),
    ];
    for (input, output) in cases.into_iter() {
        let input: f32 = q16(input).into();
        assert!((input - output).abs() < 1e-4, "{} != {}", input, output);
    }
}

#[test]
fn u24_from() {
    assert_eq!(u32::from(u24(0x010203)), 0x010203);
}

#[test]
fn u24_read() {
    let mut tape = Cursor::new(vec![0x01, 0x02, 0x03, 0xff, 0xff, 0xff]);
    assert_eq!(tape.take::<u24>().unwrap(), u24(0x010203));
    assert_eq!(tape.take::<u24>().unwrap(), u24(0xffffff));
    assert!(tape.take::<u24>().is_err());
}

#[test]
fn u24_write() {
    assert_eq!(u24(0x010203).to_bytes().unwrap(), [0x01, 0x02, 0x03]);
    assert_eq!(u24(0xffffff).to_bytes().unwrap(), [0xff, 0xff, 0xff]);
    assert!(u24(0x1000000).to_bytes().is_err());
}
