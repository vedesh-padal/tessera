//! Nested module reached from the core crate root.

pub mod inner {
    pub struct Leaf;
    pub fn leaf() {}
}

pub struct Shape;
