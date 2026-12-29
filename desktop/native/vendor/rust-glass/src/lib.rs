//! GPUI integration subset of MasterKPG/rust-glass 0.5.1 (9498b9bfe447c5d309d02ef08ca48fe99c85915c).
#![allow(dead_code)]
pub mod animation;
pub mod color;
pub mod geometry;
pub mod material;
use std::hash::{Hash, Hasher};
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct Id(pub u64);

impl Id {
    /// Creates an id from any hashable value.
    pub fn new(source: impl Hash) -> Self {
        let mut h = std::hash::DefaultHasher::new();
        source.hash(&mut h);
        Id(h.finish())
    }
    /// Derives a child id, for a part of this widget.
    pub fn with(self, source: impl Hash) -> Self {
        let mut h = std::hash::DefaultHasher::new();
        self.0.hash(&mut h);
        source.hash(&mut h);
        Id(h.finish())
    }
}
