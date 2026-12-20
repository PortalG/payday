use crate::{_core::{marker::Sized, mem}, match_impl};

/// Trait for retrieving type size.
/// 
/// # Example
/// 
/// ```
/// use payday::mem::TypeSize;
/// 
/// let x = "hello world! :D".type_size();
/// let y = (13 as u64).type_size();
/// let z = '\n'.type_size();
/// 
/// assert_eq!(x, 16);
/// assert_eq!(y, 8);
/// assert_eq!(z, 4)
/// ```
pub trait TypeSize: Sized {
    /// Returns the size of the type.
    /// 
    /// # Example
    /// 
    /// ```
    /// use payday::mem::TypeSize;
    /// 
    /// let x = "hello world! :D".type_size();
    /// let y = (13 as u64).type_size();
    /// let z = '\n'.type_size();
    /// 
    /// assert_eq!(x, 16);
    /// assert_eq!(y, 8);
    /// assert_eq!(z, 4)
    /// ```
    fn type_size(&self) -> usize {
        mem::size_of::<Self>()
    }
}

match_impl!(TypeSize => Sized);