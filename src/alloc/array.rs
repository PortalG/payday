#![allow(deprecated, unused_attributes)]
use crate::{
    _alloc::{alloc::{Allocator, Global}, boxed::Box, vec::Vec},
    _core::{default::Default, iter::{self, Iterator}, ops::{Deref, DerefMut}},
    experimental
};

experimental! {
    #[derive(Clone, Debug, Hash, PartialEq, Eq, PartialOrd, Ord)]
    pub struct Array<T, A: Allocator = Global> {
        inner: Box<[T], A>
    }
}

impl<T> Array<T> {
    pub fn new<const S: usize>(val: [T; S]) -> Self {
        Self { inner: Box::new(val) }
    }
}

impl<T: Default> Array<T> {
    pub fn with_length(len: usize) -> Self {
        Self { inner: iter::repeat_with(T::default).take(len).collect() }
    }
}

impl<T, A: Allocator> Deref for Array<T, A> {
    type Target = [T];

    fn deref(&self) -> &Self::Target {
        &self.inner
    }
}

impl<T, A: Allocator> DerefMut for Array<T, A> {
    fn deref_mut(&mut self) -> &mut Self::Target {
        &mut self.inner
    }
}