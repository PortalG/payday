#![allow(deprecated, unused_attributes, clippy::missing_safety_doc)]
use crate::{_core::{clone::Clone, mem}, match_impl, unstable};

unstable! {
    /// Trait for reinterpreting the data of self as a new type.
    /// 
    /// TODO
    pub trait Transmute: Clone {
        /// Reinterprets data as another type.
        /// 
        /// TODO
        unsafe fn transmute<T>(self) -> T {
            unsafe { mem::transmute_copy(&self) }
        }

        /// Reinterprets and clones data as another type.
        /// 
        /// TODO
        unsafe fn clone_and_transmute<T>(&self) -> T {
            unsafe { mem::transmute_copy(&self) }
        }
    }

    match_impl!(Transmute => Clone);
}