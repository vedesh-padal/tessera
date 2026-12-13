//! A small crate used as the golden fixture for the Rust adapter.
//!
//! It is not compiled by Tessera; it exists so parsing has a stable, real input.

pub mod inner {
    pub enum Mode {
        Fast,
        Safe,
    }

    pub fn describe(mode: &Mode) -> &'static str {
        match mode {
            Mode::Fast => "fast",
            Mode::Safe => "safe",
        }
    }
}

pub struct Point {
    pub x: i32,
    pub y: i32,
}

impl Point {
    pub fn new(x: i32, y: i32) -> Self {
        Self { x, y }
    }

    pub fn manhattan(&self) -> i32 {
        self.x.abs() + self.y.abs()
    }
}

// A second impl block for the same type: methods stay distinct by their
// qualified name, not by the block they appear in.
impl Point {
    pub fn origin() -> Self {
        Self { x: 0, y: 0 }
    }
}

pub trait Shape {
    fn area(&self) -> i32;
}

pub fn distance(a: &Point, b: &Point) -> i32 {
    (a.x - b.x).abs() + (a.y - b.y).abs()
}
