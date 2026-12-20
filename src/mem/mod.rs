use crate::{experimental, module_exports};

module_exports! {
    finalize,
    size,
    transmute
}

/// The exact size of a single kilobyte.
pub const KB: usize = 1024;

/// The exact size of a single megabyte.
pub const MB: usize = 1024 * KB;

/// The exact size of a single megabyte.
pub const GB: usize = 1024 * MB;

/// The exact size of a single terabyte.
pub const TB: usize = 1024 * GB;

experimental! {
    /// The exact size of an OS virtual memory page.
    pub const MEMORY_PAGE_SIZE: usize = 4 * KB;
}