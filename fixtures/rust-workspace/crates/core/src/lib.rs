//! Core crate for the cross-crate import golden fixture.

pub mod model;
pub use model::Shape as ExportedShape;

pub mod nested {
    pub struct Deep;
    pub fn helper() {}
}

pub struct Widget;
pub trait Draw {}
pub enum Mode {
    Fast,
    Slow,
}
pub const LIMIT: usize = 8;
pub fn make() -> Widget {
    Widget
}
