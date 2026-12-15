use crate::{_core::{marker::Sized, ops::Deref}, match_impl};

/// Immutable wrapper type that forbids mutable dereferencing.
/// 
/// # Example
/// 
/// ```
/// use payday::mem::Final;
/// 
/// let mut x = String::new();
/// x.push_str("hello david.");
/// 
/// let mut x = Final::wrap(x);
/// 
/// // x.push_str("ogga bogga"); would no longer work even though the owner
/// // is still mutable because of the wrapper.
/// 
/// assert_eq!(*x, "hello david.")
/// ```
pub struct Final<T> {
    inner: T
}

impl<T> Final<T> {
    /// Wraps the inner in with the wrapper.
    /// 
    /// # Example
    ///
    /// ```
    /// use payday::mem::Final;
    /// 
    /// let mut x = String::new();
    /// x.push_str("hello david.");
    /// 
    /// let mut x = Final::wrap(x);
    /// 
    /// // x.push_str("ogga bogga"); would no longer work even though the owner
    /// // is still mutable because of the wrapper.
    /// 
    /// assert_eq!(*x, "hello david.")
    /// ```
    #[inline(always)]
    pub const fn wrap(inner: T) -> Self {
        Final { inner }
    }

    /// Unwraps the inner.
    /// 
    ///# Safety
    /// 
    /// There is nothing truly unsafe about unwrapping the inner, but the
    /// wrapper is meant to keep the inner wrapped so this function is to be
    /// considered a contract breaker.
    /// 
    /// # Example
    /// 
    /// ```
    /// use payday::mem::Final;
    /// 
    /// let mut x = Final::wrap(String::new());
    /// 
    /// // `x` is no loner finalized, and can be mutated again.
    /// let mut x = unsafe { x.unfinalize() };
    /// 
    /// x.push_str("ogga bogga");
    /// 
    /// assert_eq!(x, "ogga bogga")
    /// ```
    #[inline(always)]
    pub unsafe fn unfinalize(self) -> T {
        self.inner
    }
}

impl<T> Deref for Final<T> {
    type Target = T;

    #[inline(always)]
    fn deref(&self) -> &Self::Target {
        &self.inner
    }
}

/// Trait for making self immutable.
/// 
/// # Example
/// 
/// ```
/// use payday::mem::Finalize;
/// 
/// let mut x = String::new();
/// x.push_str("hello jordan.");
/// 
/// let mut x = x.finalize();
/// 
/// // x.push_str("ogga bogga"); would no longer work even though the owner
/// // is still mutable because of the wrapper.
/// 
/// assert_eq!(*x, "hello jordan.")
/// ```
pub trait Finalize: Sized {
    /// Makes self immutable.
    /// 
    /// # Example
    /// 
    /// ```
    /// use payday::mem::Finalize;
    /// 
    /// let mut x = String::new();
    /// x.push_str("hello jordan.");
    /// 
    /// let mut x = x.finalize();
    /// 
    /// // x.push_str("ogga bogga"); would no longer work even though the owner
    /// // is still mutable because of the wrapper.
    /// 
    /// assert_eq!(*x, "hello jordan.")
    /// ```
    #[inline(always)]
    fn finalize(self) -> Final<Self> {
        Final::wrap(self)
    }
}

match_impl!(Finalize => Sized);