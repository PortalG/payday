#![allow(deprecated, unused_attributes)]
use crate::{
    _core::{clone::Clone, convert::Into, marker::Sized},
    experimental, match_impl
};

experimental! {
    /// Trait for performing type consumption conversions with function generics.
    /// 
    /// TODO
    pub trait CastInto: Sized {
        /// Casts and consumes self into a new type.
        /// 
        /// TODO
        #[inline(always)]
        fn cast_into<T>(self) -> T where Self: Into<T> {
            self.into()
        }
    }

    match_impl!(CastInto => Sized);

    /// Trait for performing type conversions with function generics.
    /// 
    /// TODO
    pub trait Cast: Clone {
        /// Casts self into a new type.
        /// 
        /// TODO
        #[inline(always)]
        fn cast<T>(&self) -> T where Self: Into<T> {
            self.clone().into()
        }
    }
}
