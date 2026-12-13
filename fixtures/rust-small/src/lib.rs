//! A small crate used as the golden fixture for the Rust adapter.
//!
//! It is not compiled by Tessera; it exists so parsing has a stable, real input.

use crate::inner::Mode;

pub use crate::inner::Mode as PublicMode;

pub mod inner {
    pub enum Mode {
        Fast,
        Safe,
    }

    pub(super) fn parent_only() {}

    pub(in crate::inner) fn inner_only() {}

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

impl Shape for Point {
    fn area(&self) -> i32 {
        self.x.abs() + self.y.abs()
    }
}

pub fn distance(a: &Point, b: &Point) -> i32 {
    (a.x - b.x).abs() + (a.y - b.y).abs()
}

pub fn sample(p: &Point, mode: &Mode) -> i32 {
    let q = Point::new(1, 2);
    let d = p.manhattan();
    let label = inner::describe(mode);
    // The call inside the macro is a token tree, never a call expression.
    debug_assert!(p.manhattan() > 0);
    let _ = label;
    distance(p, &q) + d
}

#[path = "other.rs"]
pub mod external;

pub union Bits {
    pub whole: u32,
    pub part: u8,
}

pub type Alias = Point;

pub const LIMIT: usize = 8;

pub static NAME: &str = "tessera";

macro_rules! double {
    ($value:expr) => {
        $value * 2
    };
}

pub(crate) fn crate_only() -> usize {
    LIMIT
}

fn private_helper() {}

#[test]
fn doubles_a_number() {
    assert_eq!(double!(2), 4);
}

#[cfg(test)]
mod tests {
    #[test]
    fn doubles_again() {
        assert_eq!(double!(2), 4);
    }
}
