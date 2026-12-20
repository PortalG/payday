/// Macro for easy string allocation and casting.
/// 
/// # Examples
/// 
/// ```
/// use payday::string;
/// 
/// let mut empty_string = string!();
/// empty_string.push_str("this string is now not empty!");
/// 
/// let num_string = string!(5 + 3);
/// 
/// assert_eq!(empty_string, "this string is now not empty!");
/// assert_eq!(num_string, "8")
/// ``` 
#[macro_export]
macro_rules! string {
    () => ($crate::_alloc::string::String::new());
    ($x:expr) => ($crate::_alloc::string::ToString::to_string(&$x))
}