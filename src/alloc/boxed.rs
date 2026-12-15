use crate::{
    _alloc::boxed::Box,
    _core::{clone::Clone, marker::Sized},
    match_impl
};

/// Trait for boxing via consumption of self.
/// 
/// # Example
/// 
/// ```
/// use payday::alloc::IntoBoxed;
/// 
/// let x = 13.into_boxed();
/// 
/// assert_eq!(x, Box::new(13))
/// ```
pub trait IntoBoxed: Sized {
    /// Boxes and consumes self.
    /// 
    /// # Example
    /// 
    /// ```
    /// use payday::alloc::IntoBoxed;
    /// 
    /// let x = 13.into_boxed();
    /// 
    /// assert_eq!(x, Box::new(13))
    /// ```
    #[inline(always)]
    fn into_boxed(self) -> Box<Self> {
        Box::new(self)
    }
}

match_impl!(IntoBoxed => Sized);

/// Trait for boxing via cloning of self.
/// 
/// # Example
/// 
/// ```
/// use payday::alloc::ToBoxed;
/// 
/// let x = "oh yeah baby.";
/// let y = x.to_boxed();
/// 
/// assert_eq!(Box::new(x), y)
/// ```
pub trait ToBoxed: Clone {
    /// Boxes a cloned self.
    ///
    /// # Example
    /// 
    /// ```
    /// use payday::alloc::ToBoxed;
    /// 
    /// let x = "oh yeah baby.";
    /// let y = x.to_boxed();
    /// 
    /// assert_eq!(Box::new(x), y)
    /// ```
    #[inline(always)]
    fn to_boxed(&self) -> Box<Self> {
        Box::new(self.clone())
    }
}

match_impl!(ToBoxed => Clone);

/// Macro for easier boxing and box-casting of values.
/// 
/// # Example
/// 
/// ```
/// use payday::boxed;
/// 
/// use std::{fmt::Display, io::Error};
/// 
/// // Box a value easily by just wrapping it in the macro.
/// let x = boxed![13];
/// 
/// // Provide the type of the box if desired.
/// let y = boxed!["oh yeah baby."; dyn Display];
/// 
/// // Using `?` will make the type `dyn Any`.
/// let z = boxed![true; ?];
/// 
/// // Using `!` will make the type `dyn Error`.
/// let w = boxed![Error::other("uh oh..."); !];
/// 
/// // Using `:?` will make the type `dyn Debug`.
/// let v = boxed![("trees grow on apples", 67); :?];
/// ```
#[macro_export]
macro_rules! boxed {
    ($x:expr) => ($crate::_alloc::boxed::Box::new($x));
    ($x:expr; ?) => ($crate::_alloc::boxed::Box::new($x)
        as $crate::_alloc::boxed::Box<dyn $crate::_core::any::Any>);
    ($x:expr; !) => ($crate::_alloc::boxed::Box::new($x)
        as $crate::_alloc::boxed::Box<dyn $crate::_core::error::Error>);
    ($x:expr; :?) => ($crate::_alloc::boxed::Box::new($x)
        as $crate::_alloc::boxed::Box<dyn $crate::_core::fmt::Debug>);
    ($x:expr; $t:ty) => ($crate::_alloc::boxed::Box::new($x)
        as $crate::_alloc::boxed::Box<$t>);
}