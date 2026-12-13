//! A second file reached through `#[path]` from `lib.rs`.

pub struct Handle {
    pub id: u32,
}

pub(crate) fn helper() -> Handle {
    Handle { id: 1 }
}
