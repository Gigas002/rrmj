//! What a message takes as an argument: text, or a whole number, which can choose a plural.
//! Fluent's numbers are `f64`: one past 2^53, such as a seed, goes in as text.

use std::borrow::Cow;

use fluent_bundle::FluentValue;

/// An argument as a message takes it.
pub type Value<'a> = FluentValue<'a>;

/// What [`t!`](crate::t) takes as an argument.
pub trait Arg {
    /// It as a message takes it.
    fn value(&self) -> Value<'_>;
}

impl Arg for str {
    fn value(&self) -> Value<'_> {
        Value::String(Cow::Borrowed(self))
    }
}

impl Arg for String {
    fn value(&self) -> Value<'_> {
        self.as_str().value()
    }
}

impl<T: Arg + ?Sized> Arg for &T {
    fn value(&self) -> Value<'_> {
        (**self).value()
    }
}

macro_rules! numbers {
    ($($number:ty)*) => {
        $(impl Arg for $number {
            fn value(&self) -> Value<'_> {
                Value::from(*self)
            }
        })*
    };
}

numbers! { u8 u32 u64 usize i32 }
