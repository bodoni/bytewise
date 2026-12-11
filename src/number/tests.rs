use std::io::Cursor;

use super::{q16, q32, u24};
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
fn q16_from_f32() {
    let cases: Vec<(f32, i16)> = vec![
        (0.0, 0x0000),
        (1.0, 0x4000),
        (-1.0, -0x4000),
        (1.75, 0x7000),
        (0.25, 0x1000),
        // The nearest number is taken, with ties away from zero.
        (0.00004, 0x0001),
        (0.00002, 0x0000),
        (1.5 / 16384.0, 0x0002),
        (-1.5 / 16384.0, -0x0002),
        // The bounds are not exceeded.
        (2.0, 0x7fff),
        (100.0, 0x7fff),
        (-2.0, -0x8000),
        (-100.0, -0x8000),
        (f32::NAN, 0x0000),
    ];
    for (input, output) in cases.into_iter() {
        assert_eq!(q16::from(input), q16(output), "{}", input);
    }
    for input in [-0x8000, -0x4000, -1, 0, 1, 0x1234, 0x7fff] {
        assert_eq!(q16::from(f32::from(q16(input))), q16(input));
    }
}

#[test]
fn q32_from_f32() {
    let cases: Vec<(f32, i32)> = vec![
        (0.0, 0x0000_0000),
        (1.0, 0x0001_0000),
        (-1.0, -0x0001_0000),
        (400.0, 0x0190_0000),
        (62.5, 0x003e_8000),
        (40000.0, 0x7fff_ffff),
        (-40000.0, -0x8000_0000),
    ];
    for (input, output) in cases.into_iter() {
        assert_eq!(q32::from(input), q32(output), "{}", input);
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
