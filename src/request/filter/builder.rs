use std::borrow::Cow;
use std::fmt;

use super::{Filter, OneOrMany, Operator};

/// Create a custom `Filter`.
///
/// ```
/// use modio::request::filter::{builder, Filter};
///
/// let filter: Filter = builder("foo").eq("bar");
/// ```
///
/// ## Create a custom sorting `Filter` in ascending order.
///
/// ```
/// use modio::request::filter::builder;
///
/// let filter = builder("foo").like("bar*").order_by(builder("foo").asc());
/// ```
///
/// ## Create a custom sorting `Filter` in descending order.
///
/// ```
/// use modio::request::filter::builder;
///
/// let filter = builder("foo").like("bar*").order_by(builder("foo").desc());
/// ```
pub fn builder<S: Into<Cow<'static, str>>>(name: S) -> Builder {
    Builder { name: name.into() }
}

/// Builder for custom filters.
pub struct Builder {
    name: Cow<'static, str>,
}

impl Builder {
    /// Creates `=` filter.
    pub fn eq<T: fmt::Display, V: Into<OneOrMany<T>>>(self, value: V) -> Filter {
        Filter::new(self.name, Operator::Equals, value)
    }

    /// Creates `-not=` filter.
    pub fn ne<T: fmt::Display, V: Into<OneOrMany<T>>>(self, value: V) -> Filter {
        Filter::new(self.name, Operator::Not, value)
    }

    /// Creates `-lk=` filter.
    pub fn like<T: fmt::Display, V: Into<OneOrMany<T>>>(self, value: V) -> Filter {
        Filter::new(self.name, Operator::Like, value)
    }

    /// Creates `-not-lk=` filter.
    pub fn not_like<T: fmt::Display, V: Into<OneOrMany<T>>>(self, value: V) -> Filter {
        Filter::new(self.name, Operator::NotLike, value)
    }

    /// Creates `-in=` filter.
    pub fn eq_any<T: fmt::Display, V: Into<OneOrMany<T>>>(self, value: V) -> Filter {
        Filter::new(self.name, Operator::In, value)
    }

    /// Creates `-not-in=` filter.
    pub fn ne_all<T: fmt::Display, V: Into<OneOrMany<T>>>(self, value: V) -> Filter {
        Filter::new(self.name, Operator::NotIn, value)
    }

    /// Creates `-max=` filter.
    pub fn le<T: fmt::Display, V: Into<OneOrMany<T>>>(self, value: V) -> Filter {
        Filter::new(self.name, Operator::Max, value)
    }

    /// Creates `-st=` filter.
    pub fn lt<T: fmt::Display, V: Into<OneOrMany<T>>>(self, value: V) -> Filter {
        Filter::new(self.name, Operator::SmallerThan, value)
    }

    /// Creates `-min=` filter.
    pub fn ge<T: fmt::Display, V: Into<OneOrMany<T>>>(self, value: V) -> Filter {
        Filter::new(self.name, Operator::Min, value)
    }

    /// Creates `-gt=` filter.
    pub fn gt<T: fmt::Display, V: Into<OneOrMany<T>>>(self, value: V) -> Filter {
        Filter::new(self.name, Operator::GreaterThan, value)
    }

    /// Creates `-bitwise-and=` filter.
    pub fn bit_and<T: fmt::Display, V: Into<OneOrMany<T>>>(self, value: V) -> Filter {
        Filter::new(self.name, Operator::BitwiseAnd, value)
    }

    /// Creates sorting filter in ascending order.
    pub fn asc(self) -> Filter {
        Filter::new_order_by_asc(self.name)
    }

    /// Creates sorting filter in descending order.
    pub fn desc(self) -> Filter {
        Filter::new_order_by_desc(self.name)
    }
}
