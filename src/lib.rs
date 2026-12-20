#![cfg_attr(not(feature = "std"), no_std)]
#![no_implicit_prelude]

#[doc(hidden)] #[cfg(feature = "std")]
pub extern crate std as _std;

#[doc(hidden)] #[cfg(feature = "alloc")]
pub extern crate alloc as _alloc;

#[doc(hidden)]
pub extern crate core as _core;

/// Automation macros.
mod auto;

modules! {
    #[cfg(feature = "alloc")]
    pub alloc   => "Allocation extras.",
    pub cheap   => "Cheap allocation alternatives.",
    pub convert => "Conversion extras.",
    pub hint    => "Hinted extras.",
    pub mem     => "Memory extras.",
    pub sync    => "Synced extras."
}