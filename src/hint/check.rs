#![allow(deprecated, unused_attributes)]
use crate::{_core::{hint, marker::Sized}, experimental, match_impl};

experimental! {
    /// Trait for hinting to the compiler to stop optimizing self and force runtime
    /// checks.
    /// 
    /// TODO
    pub trait Check: Sized {
        /// Hints to the compiler to stop optimizing and force runtime checks from
        /// here on out.
        /// 
        /// TODO
        #[inline(always)]
        fn check(self) -> Self {
            hint::black_box(self)
        }
    }
    
    match_impl!(Check => Sized);
}