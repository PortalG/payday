#![allow(deprecated, unused_attributes)]
use crate::{
    _core::{cell::UnsafeCell, convert::AsRef, ops::Deref},
    impl_marker, unstable
};

unstable! {
    /// Trait for marking types as data-race "safe".
    /// 
    /// Truly, data-races are never safe, but fatal crashes can be navigated around.
    /// 
    /// # Safety
    /// 
    /// This trait should only be implemented if the type guarantees that it won't
    /// cause a fatal crash from an invalid bit-pattern or partial-write, and that
    /// it won't be optimized in a way where the compiler takes assumptions that
    /// leaves the program dangerous at runtime.
    pub unsafe trait DataRace {}

    impl_marker![i8, i16, i32, i64, i128, u8, u16, u32, u64, u128; unsafe DataRace];

    /// Cell type for nonfatal data-races.
    /// 
    /// **THIS TYPE BREAKS RUST'S CONTRACT ON UNDEFINED BEHAVIOR. USE ONLY AS
    /// NEEDED.**
    /// 
    /// [`DataRace`] acts as a whitelist trait for types where it can be guaranteed
    /// that invalid bit-patterns or partial-writes wont trigger any unexpected
    /// crashes, allowing safer alternatives to be made and used instead. Usually
    /// these alternatives perform runtime checks to validate that a value is not
    /// corrupted.
    pub struct RaceCell<T: DataRace> {
        inner: UnsafeCell<T>
    }
}

impl<T: DataRace> RaceCell<T> {
    /// Creates a new [`RaceCell`] from a constant value.
    pub const fn new(x: T) -> Self {
        Self { inner: UnsafeCell::new(x) }
    }

    /// Returns a mutable reference to the inner value.
    /// 
    /// This is a bit of an anti-pattern, and should be replaced with the more
    /// widely supported and accepted [`RaceCell::write`] or [`RaceCell::set`]
    /// if possible.
    /// 
    /// [`AsMut`] is not implemented for this type because the idea is that
    /// while the owner shouldn't be mutable, the data should be allowed to
    /// hand out as many mutable references as needed.
    #[allow(clippy::mut_from_ref)]
    pub const fn as_mut(&self) -> &mut T {
        unsafe { self.inner.as_mut_unchecked() }
    }

    /// Returns a pointer to the inner value.
    pub const fn as_ptr(&self) -> *mut T {
        self.inner.get()
    }

    /// Reads and returns a copy of the current inner value.
    /// 
    /// Same as [`RaceCell::get`].
    pub fn read(&self) -> T {
        unsafe { self.as_ptr().read_volatile() }
    }

    /// Writes a new value to the cell, overwriting the current inner value.
    /// 
    /// While not fatal, try to write only when you know there isn't another
    /// write being performed at the same exact time as it can lead to
    /// corruption.
    /// 
    /// Same as [`RaceCell::set`].
    pub fn write(&self, val: T) {
        unsafe { self.as_ptr().write_volatile(val) };
    }

    /// Returns a copy of the current inner value.
    /// 
    /// Same as [`RaceCell::read`].
    pub fn get(&self) -> T {
        self.read()
    }

    /// Sets a new value to the cell, overwriting the current inner value.
    ///
    /// While not fatal, try to write only when you know there isn't another
    /// write being performed at the same exact time as it can lead to
    /// corruption.
    /// 
    /// Same as [`RaceCell::write`].
    pub fn set(&self, val: T) {
        self.write(val);
    }
}

impl<T: DataRace> AsRef<T> for RaceCell<T> {
    fn as_ref(&self) -> &T {
        unsafe { self.inner.as_ref_unchecked() }
    }
}

impl<T: DataRace> Deref for RaceCell<T> {
    type Target = T;
    
    fn deref(&self) -> &Self::Target {
        self.as_ref()
    }
}