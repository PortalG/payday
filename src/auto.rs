/// Macro for implementing a fully defined trait for every type that implements
/// the matching generic.
/// 
/// # Example
/// 
/// ```
/// use payday::match_impl;
/// 
/// trait MyTrait: Sized {
///     fn into_message(self) -> &'static str {
///         "oh yeah baby."
///     }
/// }
/// 
/// // Implements `MyTrait` for anything `Sized`.
/// match_impl!(MyTrait => Sized);
/// 
/// trait MyOtherTrait {
///     fn say_hello() {
///         println!("hello! :D");
///     }
/// }
/// 
/// // Use `*` to target every possible type.
/// match_impl!(MyOtherTrait => *);
/// 
/// unsafe trait MyUnsafeTrait {
///     fn ooo_very_unsafe() {
///         println!("be careful implementing this one!")
///     }
/// }
/// 
/// // Prefix trait with `unsafe` if the trait implementation is unsafe.
/// match_impl!(unsafe MyUnsafeTrait => *);
/// ```
#[macro_export]
macro_rules! match_impl {
    (unsafe $trait:path => *) => {
        unsafe impl<T> $trait for T {}
    };
    (unsafe $trait:path => $($generic:tt)*) => {
        unsafe impl<T: $($generic)*> $trait for T {}
    };
    ($trait:path => *) => {
        impl<T> $trait for T {}
    };
    ($trait:path => $($generic:tt)*) => {
        impl<T: $($generic)*> $trait for T {}
    };
}

/// Macro for implementing a marker trait for multiple types.
/// 
/// # Example
/// 
/// ```
/// use payday::impl_marker;
/// 
/// trait MyFavorite {}
/// 
/// impl_marker![String, Vec<u8>, u64; MyFavorite];
/// 
/// unsafe trait MyUnsafeFavorite {}
/// 
/// // Prefix trait with `unsafe` if the trait implementation is unsafe.
/// impl_marker![Option<u8>, bool, char; unsafe MyUnsafeFavorite];
/// ```
#[macro_export]
macro_rules! impl_marker {
    ($($type:ty),* $(,)?; unsafe $trait:path) => {
        $(unsafe impl $trait for $type {})*
    };
    ($($type:ty),* $(,)?; $trait:path) => {
        $(impl $trait for $type {})*
    };
}

/// Macro for linking a list of module files to the current module.
/// 
/// Helpful for keeping a nice and clean list of submodules.
/// 
/// # Example
/// 
/// ```ignore
/// use payday::modules;
/// 
/// modules! {
///     // Modules defined here can still have attributes.
///     #[cfg(feature = "alloc")]
///     alloc_only,
///     // Visibility is alterable.
///     pub my_cool_mod => "This is a doc comment!",
///     #[doc = "You can also specify doc comments like this."]
///     stuff
/// }
/// 
/// // The module files still need to be located in the current directory.
/// ```
#[macro_export]
macro_rules! modules {
    ($($(#[$meta:meta])* $vis:vis $mod:ident $(=> $doc:literal)?),* $(,)?) => {
        $($(#[$meta])* $(#[doc = $doc])? $vis mod $mod;)*
    };
}

/// Macro for linking and exporting all defined functions, types, traits, etc.
/// from a list of module files into the current module.
/// 
/// For example, if one of the module files listed had a public struct called
/// `MyData`, `MyData` would be exposed to the current module as well.
/// 
/// # Example
/// 
/// ```ignore
/// use payday::module_exports;
/// 
/// module_exports! {
///     // Modules defined here can still have attributes.
///     #[cfg(feature = "alloc")]
///     alloc_only,
///     // Visibility is alterable.
///     pub my_cool_mod => "This is a doc comment!",
///     #[doc = "You can also specify doc like this."]
///     stuff
/// }
/// 
/// // The module files still need to be located in the current directory.
/// ```
#[macro_export]
macro_rules! module_exports {
    ($($(#[$meta:meta])* $vis:vis $mod:ident $(=> $doc:literal)?),* $(,)?) => {
        $($(#[$meta])* $(#[doc = $doc])? $vis mod $mod; pub use $mod::*;)*
    };
}

/// Macro for generating a tests module with a list of matching tests to
/// perform.
/// 
/// # Example
/// 
/// ```
/// use payday::tests;
/// 
/// tests! {
///     test_eq => assert!(true),
///     test_print => {
///         println!("hello world! :D");
///         println!("here is another println! statement!")
///     }
/// }
/// ```
#[macro_export]
macro_rules! tests {
    ($($(#[$meta:meta])* $name:ident => $($x:expr)*),* $(,)?) => {
        #[cfg(test)]
        mod tests {
            #[allow(unused_imports)]
            use super::*;

            $($(#[$meta])* #[test] fn $name() { $($x)* })*
        }
    };
}

/// Macro for forcing compile-time expressions.
/// 
/// Just a prettier way to write `const {...}`.
/// 
/// # Example
/// 
/// ```
/// use payday::const_expr;
/// 
/// let x = const_expr!(3 + 1 * 5);
/// 
/// assert_eq!(x, 8)
/// ```
#[macro_export]
macro_rules! const_expr {
    ($x:expr) => (const { $x });
}

/// Macro for asserting constant values or behavior.
/// 
/// # Example
/// 
/// ```
/// use payday::const_assert;
/// 
/// const_assert!(true);
/// const_assert!(5 + 4 != 10, "Math works!");
/// ```
#[macro_export]
macro_rules! const_assert {
    ($x:expr) => {
        const _:() = $crate::_core::assert!($x);
    };
    ($x:expr, $msg:literal) => {
        const _:() = $crate::_core::assert!($x, $msg);
    }
}

/// Macro for asserting equal constants.
/// 
/// # Example
/// 
/// ```
/// use payday::const_assert_eq;
/// 
/// const_assert_eq!(true, true);
/// const_assert_eq!(5 + 5, 10, "Math works!");
/// ```
#[macro_export]
macro_rules! const_assert_eq {
    ($x:expr, $y:expr) => {
        const _:() = $crate::_core::assert!($x == $y);
    };
    ($x:expr, $y:expr, $msg:literal) => {
        const _:() = $crate::_core::assert!($x == $y, $msg);
    }
}

/// Macro for defining a list of let declarations and performing value matching.
/// 
/// If you have `x`, `y`, and `z` as lets and you want them to all be assigned
/// `10`, you can match each let to `10` in one line.
/// 
/// # Example
/// 
/// ```
/// use payday::let_all;
/// 
/// let_all! {
///     x = 5,
///     // If no value is given to a mut, variables will
///     // just be initialized to `Default::default()`.
///     mut y: String,
///     // Use `()` if the let mut must be uninitialized.
///     mut z: u32 = (),
///     // Because this isn't mut, `w` will always
///     // be left uninitialized until initialized.    
///     w: char,
/// 
///     // You can also assign multiple lets to one value.
///     (x, y: u32, z: i64) => 13,
/// 
///     mut f: String,
///     // Make sure to use `clone` when you need copies.
///     mut (z, w, c, v) => f.clone(),
/// 
///     // Regular let matching works here as well.
///     mut (width, height): (i32, u32) = (-52, 310)
/// }
/// 
/// ```
#[macro_export]
macro_rules! let_all {
    () => {};

    // Matching mut.
    (mut ($($id:ident$(: $type:ty)?),* $(,)?)
    $(, $($rest:tt)*)?) => {
        $(let mut $id$(: $type)? =
            $crate::_core::default::Default::default();)*
        $crate::let_all! { $($($rest)*)? }
    };
    (mut ($($id:ident$(: $type:ty)?),* $(,)?) => ()
    $(, $($rest:tt)*)?) => {
        $(let mut $id$(: $type)?;)*
        $crate::let_all! { $($($rest)*)? }
    };
    (mut ($($id:ident$(: $type:ty)?),* $(,)?) => $x:expr
    $(, $($rest:tt)*)?) => {
        $(let mut $id$(: $type)? = $x;)*
        $crate::let_all! { $($($rest)*)? }
    };

    // Regular matching mut.
    (mut ($($id:ident),* $(,)?)$(: $type:ty)?
    $(, $($rest:tt)*)?) => {
        let ($(mut $id),*)$(: $type)? =
            $crate::_core::default::Default::default();
        $crate::let_all! { $($($rest)*)? }
    };
    (mut ($($id:ident),* $(,)?)$(: $type:ty)? = ()
    $(, $($rest:tt)*)?) => {
        let ($(mut $id),*)$(: $type)?;
        $crate::let_all! { $($($rest)*)? }
    };
    (mut ($($id:ident),* $(,)?)$(: $type:ty)? = $x:expr
    $(, $($rest:tt)*)?) => {
        let ($(mut $id),*)$(: $type)? = $x;
        $crate::let_all! { $($($rest)*)? }
    };

    // Singular mut.
    (mut $id:ident$(: $type:ty)?
    $(, $($rest:tt)*)?) => {
        let mut $id$(: $type)? =
            $crate::_core::default::Default::default();
        $crate::let_all! { $($($rest)*)? }
    };
    (mut $id:ident$(: $type:ty)? = ()
    $(, $($rest:tt)*)?) => {
        let mut $id$(: $type)?;
        $crate::let_all! { $($($rest)*)? }
    };
    (mut $id:ident$(: $type:ty)? = $x:expr
    $(, $($rest:tt)*)?) => {
        let mut $id$(: $type)? = $x;
        $crate::let_all! { $($($rest)*)? }
    };
    
    // Matching.
    (($($id:ident$(: $type:ty)?),* $(,)?) $(=> ())?
    $(, $($rest:tt)*)?) => {
        $(let $id$(: $type)?;)*
        $crate::let_all! { $($($rest)*)? }
    };
    (($($id:ident$(: $type:ty)?),* $(,)?) => $x:expr
    $(, $($rest:tt)*)?) => {
        $(let $id$(: $type)? = $x;)*
        $crate::let_all! { $($($rest)*)? }
    };

    // Regular matching.
    (($($id:ident),* $(,)?)$(: $type:ty)? $(= ())?
    $(, $($rest:tt)*)?) => {
        let ($($id),*)$(: $type)?;
        $crate::let_all! { $($($rest)*)? }
    };
    (($($id:ident),* $(,)?)$(: $type:ty)? = $x:expr
    $(, $($rest:tt)*)?) => {
        let ($($id),*)$(: $type)? = $x;
        $crate::let_all! { $($($rest)*)? }
    };

    // Singular.
    ($id:ident$(: $type:ty)? $(= ())?
    $(, $($rest:tt)*)?) => {
        let $id$(: $type)?;
        $crate::let_all! { $($($rest)*)? }
    };
    ($id:ident$(: $type:ty)? = $x:expr
    $(, $($rest:tt)*)?) => {
        let $id$(: $type)? = $x;
        $crate::let_all! { $($($rest)*)? }
    };
}

/// Macro for deprecating multiple items.
/// 
/// # Example
/// ```
/// use payday::deprecate;
/// 
/// deprecate! {
///     note = "this is an optional note!";
/// 
///     pub fn my_function() {
///         println!("something's fishy...")
///     }
/// 
///     pub struct MyStruct(i32, u32);
/// }
/// ``` 
#[macro_export]
macro_rules! deprecate {
    (note = $note:literal; $($item:item)*) => {
        $(#[deprecated(note = $note)] $item)*
    };
    ($($item:item)*) => {
        $(#[deprecated] $item)*
    };
}

/// Macro for marking items as experimental.
/// 
/// This will attach a deprecation warning that the item is purely experimental
/// and might be altered or flat-out removed in a future release.
/// 
/// # Example
/// 
/// ```
/// use payday::experimental;
/// 
/// experimental! {
///     pub fn my_experimental_function() {
///         println!("be careful!")
///     }
/// }
/// ```
#[macro_export]
macro_rules! experimental {
    ($($item:item)*) => {
        $(#[deprecated(note = "this item is marked as experimental; \
        heavy altercation or flat-out removal of this item may occur in a \
        future release.")]
        $item)*
    };
}

/// Macro for marking items as unstable.
/// 
/// This will attach a deprecation warning that the item is unstable and should
/// be used cautiously in production.
/// 
/// # Example
/// 
/// ```
/// use payday::experimental;
/// 
/// unstable! {
///     pub fn my_unstable_function() {
///         println!("i might even be unsafe...")
///     }
/// }
/// ```
#[macro_export]
macro_rules! unstable {
    ($($item:item)*) => {
        $(#[deprecated(note = "this item is marked as unstable; \
        use cautiously in production.")] $item)*
    };
}

/// Macro for marking items as stable.
/// 
/// Functionally, this macro does nothing and is only used to indicate
/// stability in production.
/// 
/// # Example
/// 
/// ```
/// use payday::stable;
/// 
/// stable! {
///     pub fn my_stable_function() {
///         println!("completely stable and ready to use!")
///     }
/// }
/// ```
#[macro_export]
macro_rules! stable {
    ($($item:item)*) => {
        $($item)*
    };
}

/// Macro for indicating when an external docfile is being linked.
/// 
/// This macro is the exact same as `include_str!`, just a little easier to
/// read and digest.
/// 
/// # Example
/// 
/// ```ignore
/// use payday::docfile;
/// 
/// #[doc = docfile!("my_doc.md")] // Defaults to "doc.md" if none is specified.
/// pub fn my_documented_fn() {
///     println!("this function is well documented!")
/// }
/// ```
#[macro_export]
macro_rules! docfile {
    () => ($crate::_core::include_str!("doc.md"));
    ($path:literal) => ($crate::_core::include_str!($path));
}

tests! {
    #[allow(unused_variables, unused_mut)]
    let_all_variants => {
        // Empty.
        let_all! {}
        
        let_all! {
            // Matching mut to uninitialized.
            mut (x: i32, y: (i8, u8), z: f64) => (),
            // Matching mut to expression.
            mut (x, y: u32, z) => 0,
            // Matching mut to none. (default)
            mut (x: char, y: bool, z: usize),

            // Regular let matching mut to uninitialized.
            mut (x, y, z): (u32, i16, f32) = (),
            // Regular let matching mut to expression.
            mut (x, y, z): (u32, i16, f32) = (13, -52, 3.333),
            // Regular let matching mut to none. (default)
            mut (x, y, z): (u32, i16, f32),

            // Singular mut to uninitialized.
            mut x: u64 = (),
            // Singular mut to expression
            mut x: i64 = -128,
            // Singular mut to none. (default)
            mut x: char,

            // Matching to uninitialized.
            (x: i32, y: (i8, u8), z: f64) => (),
            (x: char, y: bool, z: usize),
            // Matching to expression.
            (x, y: u32, z) => 0,

            // Regular let matching to uninitialized.
            (x, y, z): (u32, i16, f32) = (),
            (x, y, z): (u32, i16, f32),
            // Regular let matching to expression.
            (x, y, z): (u32, i16, f32) = (13, -52, 3.333),

            // Singular to uninitialized.
            x: u64 = (),
            x: char,
            // Singular to expression.
            x: i64 = -128,
        }
    }
}