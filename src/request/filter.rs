//! Filtering and sorting
use std::borrow::Cow;
use std::collections::BTreeMap;
use std::fmt;

macro_rules! filter {
    (
        $(#[$outer:meta])*
        $type:ident($name:literal) => [$($tt:tt)*]
    ) => {
        $(#[$outer])*
        pub struct $type;

        const _: () = {
            static NAME: &str = $name;

            __impl_filter_traits!($type [$($tt)*]);

            impl crate::request::filter::sealed::FilterPriv for $type {}
        };
    };
}

/// macros: `__impl_filter_*` {{{
macro_rules! __impl_filter_traits {
    ($type:ident [$($trait:ident),*]) => {
        $(__impl_filter_traits!($type, $trait);)*
    };

    ($type:ident, Contains) => {
        __impl_filter_contains!($type);
    };
    ($type:ident, Eq) => {
        __impl_filter_eq!($type);
    };
    ($type:ident, Like) => {
        __impl_filter_like!($type);
    };
    ($type:ident, In) => {
        __impl_filter_in!($type);
    };
    ($type:ident, Cmp) => {
        __impl_filter_cmp!($type);
    };
    ($type:ident, Bit) => {
        __impl_filter_bit!($type);
    };
    ($type:ident, OrderBy) => {
        __impl_filter_order_by!($type);
    };
}

macro_rules! __impl_filter_contains {
    ($type:ty) => {
        impl crate::request::filter::Contains for $type {
            fn contains<T, V>(value: V) -> Filter
            where
                T: std::fmt::Display,
                V: Into<crate::request::filter::OneOrMany<T>>,
            {
                crate::request::filter::builder(NAME).eq(value)
            }
        }
    };
}

macro_rules! __impl_filter_eq {
    ($type:ty) => {
        impl crate::request::filter::Eq for $type {
            fn eq<T, V>(value: V) -> crate::request::filter::Filter
            where
                T: std::fmt::Display,
                V: Into<crate::request::filter::OneOrMany<T>>,
            {
                crate::request::filter::builder(NAME).eq(value)
            }

            fn ne<T, V>(value: V) -> crate::request::filter::Filter
            where
                T: std::fmt::Display,
                V: Into<crate::request::filter::OneOrMany<T>>,
            {
                crate::request::filter::builder(NAME).ne(value)
            }
        }
    };
}

macro_rules! __impl_filter_like {
    ($type:ty) => {
        impl crate::request::filter::Like for $type {
            fn like<T, V>(value: V) -> crate::request::filter::Filter
            where
                T: std::fmt::Display,
                V: Into<crate::request::filter::OneOrMany<T>>,
            {
                crate::request::filter::builder(NAME).like(value)
            }

            fn not_like<T, V>(value: V) -> crate::request::filter::Filter
            where
                T: std::fmt::Display,
                V: Into<crate::request::filter::OneOrMany<T>>,
            {
                crate::request::filter::builder(NAME).not_like(value)
            }
        }
    };
}

macro_rules! __impl_filter_in {
    ($type:ty) => {
        impl crate::request::filter::In for $type {
            fn eq_any<T, V>(value: V) -> crate::request::filter::Filter
            where
                T: std::fmt::Display,
                V: Into<crate::request::filter::OneOrMany<T>>,
            {
                crate::request::filter::builder(NAME).eq_any(value)
            }

            fn ne_all<T, V>(value: V) -> crate::request::filter::Filter
            where
                T: std::fmt::Display,
                V: Into<crate::request::filter::OneOrMany<T>>,
            {
                crate::request::filter::builder(NAME).ne_all(value)
            }
        }
    };
}

macro_rules! __impl_filter_cmp {
    ($type:ty) => {
        impl crate::request::filter::Cmp for $type {
            fn le<T, V>(value: V) -> crate::request::filter::Filter
            where
                T: std::fmt::Display,
                V: Into<crate::request::filter::OneOrMany<T>>,
            {
                crate::request::filter::builder(NAME).le(value)
            }

            fn ge<T, V>(value: V) -> crate::request::filter::Filter
            where
                T: std::fmt::Display,
                V: Into<crate::request::filter::OneOrMany<T>>,
            {
                crate::request::filter::builder(NAME).ge(value)
            }

            fn gt<T, V>(value: V) -> crate::request::filter::Filter
            where
                T: std::fmt::Display,
                V: Into<crate::request::filter::OneOrMany<T>>,
            {
                crate::request::filter::builder(NAME).gt(value)
            }

            fn lt<T, V>(value: V) -> crate::request::filter::Filter
            where
                T: std::fmt::Display,
                V: Into<crate::request::filter::OneOrMany<T>>,
            {
                crate::request::filter::builder(NAME).lt(value)
            }
        }
    };
}

macro_rules! __impl_filter_bit {
    ($type:ty) => {
        impl crate::request::filter::BitwiseAnd for $type {
            fn bit_and<T, V>(value: V) -> crate::request::filter::Filter
            where
                T: std::fmt::Display,
                V: Into<crate::request::filter::OneOrMany<T>>,
            {
                crate::request::filter::builder(NAME).bit_and(value)
            }
        }
    };
}

macro_rules! __impl_filter_order_by {
    ($type:ty) => {
        impl crate::request::filter::OrderBy for $type {
            fn asc() -> crate::request::filter::Filter {
                crate::request::filter::builder(NAME).asc()
            }

            fn desc() -> crate::request::filter::Filter {
                crate::request::filter::builder(NAME).desc()
            }
        }
    };
}
// }}}

/// A `prelude` for using common filters and importing traits.
/// ```
/// use modio::request::filter::prelude::*;
/// ```
#[rustfmt::skip]
pub mod prelude {
    pub use super::BitwiseAnd;
    pub use super::Contains;
    pub use super::Cmp;
    pub use super::OrderBy;
    pub use super::Eq;
    pub use super::In;
    pub use super::Like;

    pub use super::Filter;
    pub use super::OneOrMany;

    filter!(Fulltext("_q") => [Contains]);
    filter!(Id("id") => [Eq, In, Cmp, OrderBy]);
    filter!(Name("name") => [Eq, Like, In, OrderBy]);
    filter!(NameId("name_id") => [Eq, Like, In, OrderBy]);
    filter!(ModId("mod_id") => [Eq, In, Cmp, OrderBy]);
    filter!(Status("status") => [Eq, In, Cmp, OrderBy]);
    filter!(DateAdded("date_added") => [Eq, In, Cmp, OrderBy]);
    filter!(DateUpdated("date_updated") => [Eq, In, Cmp, OrderBy]);
    filter!(DateLive("date_live") => [Eq, In, Cmp, OrderBy]);
    filter!(
        /// Unique id of the user who has ownership of the objects.
        SubmittedBy("submitted_by") => [Eq, In, Cmp, OrderBy]
    );
    filter!(
        /// Display name of the user who has ownership of the objects.
        SubmittedByDisplayName("submitted_by_display_name") => [Eq, Like, In, OrderBy]
    );

    /// Create a `Filter` with a limit to paginate through results.
    ///
    /// ```
    /// use modio::request::filter::prelude::*;
    ///
    /// let filter = with_limit(10).offset(10);
    /// ```
    pub fn with_limit(limit: usize) -> Filter {
        Filter::with_limit(limit)
    }

    /// Create a `Filter` with an offset to paginate through results.
    ///
    /// ```
    /// use modio::request::filter::prelude::*;
    ///
    /// let filter = with_offset(10).limit(10);
    /// ```
    pub fn with_offset(offset: usize) -> Filter {
        Filter::with_offset(offset)
    }
}

pub(crate) mod sealed {
    pub trait FilterPriv {}
}

pub trait Contains: sealed::FilterPriv {
    fn contains<T: fmt::Display, V: Into<OneOrMany<T>>>(value: V) -> Filter;
}

pub trait Eq: sealed::FilterPriv {
    /// Creates `=` filter.
    fn eq<T: fmt::Display, V: Into<OneOrMany<T>>>(value: V) -> Filter;

    /// Creates `-not=` filter.
    fn ne<T: fmt::Display, V: Into<OneOrMany<T>>>(value: V) -> Filter;
}

pub trait Like: sealed::FilterPriv {
    /// Creates `-lk=` filter.
    fn like<T: fmt::Display, V: Into<OneOrMany<T>>>(value: V) -> Filter;

    /// Creates `-not-lk=` filter.
    fn not_like<T: fmt::Display, V: Into<OneOrMany<T>>>(value: V) -> Filter;
}

pub trait In: sealed::FilterPriv {
    /// Creates `-in=` filter.
    fn eq_any<T: fmt::Display, V: Into<OneOrMany<T>>>(value: V) -> Filter;

    /// Creates `-not-in=` filter.
    fn ne_all<T: fmt::Display, V: Into<OneOrMany<T>>>(value: V) -> Filter;
}

pub trait Cmp: sealed::FilterPriv {
    /// Creates `-max=` filter.
    fn le<T: fmt::Display, V: Into<OneOrMany<T>>>(value: V) -> Filter;

    /// Creates `-st=` filter.
    fn lt<T: fmt::Display, V: Into<OneOrMany<T>>>(value: V) -> Filter;

    /// Creates `-min=` filter.
    fn ge<T: fmt::Display, V: Into<OneOrMany<T>>>(value: V) -> Filter;

    /// Creates `-gt=` filter.
    fn gt<T: fmt::Display, V: Into<OneOrMany<T>>>(value: V) -> Filter;
}

pub trait BitwiseAnd: sealed::FilterPriv {
    /// Creates `-bitwise-and=` filter.
    fn bit_and<T: fmt::Display, V: Into<OneOrMany<T>>>(value: V) -> Filter;
}

pub trait OrderBy: sealed::FilterPriv {
    /// Creates sorting filter in ascending order.
    fn asc() -> Filter;

    /// Creates sorting filter in descending order.
    fn desc() -> Filter;
}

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

#[derive(Clone, Default)]
pub struct Filter {
    filters: BTreeMap<(Cow<'static, str>, Operator), OneOrMany<String>>,
    order_by: Option<Sorting>,
    limit: Option<usize>,
    offset: Option<usize>,
}

impl Filter {
    pub(crate) fn new<S, T, V>(name: S, op: Operator, value: V) -> Filter
    where
        S: Into<Cow<'static, str>>,
        T: fmt::Display,
        V: Into<OneOrMany<T>>,
    {
        let mut filters = BTreeMap::new();
        filters.insert((name.into(), op), value.into().to_string());
        Filter {
            filters,
            ..Default::default()
        }
    }

    pub(crate) fn new_order_by_asc<S>(name: S) -> Filter
    where
        S: Into<Cow<'static, str>>,
    {
        Filter {
            order_by: Some(Sorting::Asc(name.into())),
            ..Default::default()
        }
    }

    pub(crate) fn new_order_by_desc<S>(name: S) -> Filter
    where
        S: Into<Cow<'static, str>>,
    {
        Filter {
            order_by: Some(Sorting::Desc(name.into())),
            ..Default::default()
        }
    }

    pub(crate) fn with_limit(limit: usize) -> Filter {
        Filter {
            limit: Some(limit),
            ..Default::default()
        }
    }

    pub(crate) fn with_offset(offset: usize) -> Filter {
        Filter {
            offset: Some(offset),
            ..Default::default()
        }
    }

    #[must_use]
    pub fn and(self, mut other: Filter) -> Filter {
        let Filter { mut filters, .. } = self;
        filters.append(&mut other.filters);
        Filter {
            filters,
            order_by: other.order_by.or(self.order_by),
            limit: other.limit.or(self.limit),
            offset: other.offset.or(self.offset),
        }
    }

    #[must_use]
    pub fn order_by(self, other: Filter) -> Filter {
        Filter {
            order_by: other.order_by.or(self.order_by),
            ..self
        }
    }

    #[must_use]
    pub fn limit(self, limit: usize) -> Filter {
        Filter {
            limit: Some(limit),
            ..self
        }
    }

    #[must_use]
    pub fn offset(self, offset: usize) -> Filter {
        Filter {
            offset: Some(offset),
            ..self
        }
    }
}

impl std::ops::Add for Filter {
    type Output = Self;

    fn add(self, other: Self) -> Self {
        self.and(other)
    }
}

impl fmt::Display for Filter {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match serde_json::to_string(&self) {
            Ok(s) => f.write_str(&s),
            Err(_) => Err(fmt::Error),
        }
    }
}

#[doc(hidden)]
impl serde::ser::Serialize for Filter {
    fn serialize<S>(&self, serializer: S) -> std::result::Result<S::Ok, S::Error>
    where
        S: serde::ser::Serializer,
    {
        use serde::ser::SerializeMap;

        let len = self.filters.len()
            + self.limit.as_ref().map(|_| 1).unwrap_or_default()
            + self.offset.as_ref().map(|_| 1).unwrap_or_default()
            + self.order_by.as_ref().map(|_| 1).unwrap_or_default();

        let mut map = serializer.serialize_map(Some(len))?;
        for ((name, op), value) in &self.filters {
            map.serialize_key(&format!("{name}{op}"))?;
            match value {
                OneOrMany::One(v) => map.serialize_value(v)?,
                OneOrMany::Many(v) => {
                    let mut iter = v.iter().peekable();
                    let mut value = String::new();

                    while let Some(s) = iter.next() {
                        value.push_str(s);

                        if iter.peek().is_some() {
                            value.push(',');
                        }
                    }

                    map.serialize_value(&value)?;
                }
            }
        }
        if let Some(ref limit) = self.limit {
            map.serialize_entry("_limit", limit)?;
        }
        if let Some(ref offset) = self.offset {
            map.serialize_entry("_offset", offset)?;
        }
        if let Some(ref order_by) = self.order_by {
            map.serialize_entry("_sort", order_by)?;
        }
        map.end()
    }
}

#[derive(Clone)]
enum Sorting {
    Asc(Cow<'static, str>),
    Desc(Cow<'static, str>),
}

impl serde::ser::Serialize for Sorting {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        match self {
            Sorting::Asc(asc) => serializer.serialize_str(asc),
            Sorting::Desc(desc) => {
                let mut s = String::from('-');
                s.push_str(desc);
                serializer.serialize_str(&s)
            }
        }
    }
}

/// Filter operators of mod.io.
///
/// See [mod.io docs](https://docs.mod.io/restapiref/#filtering) for more information.
#[derive(Clone, Debug, Eq, PartialEq, Ord, PartialOrd)]
pub(crate) enum Operator {
    /// Equal to (`id=1`)
    Equals,
    /// Not equal to (`id-not=1`)
    Not,
    /// Equivalent to SQL's `LIKE`. `*` is equivalent to SQL's `%`. (`name-lk=foo*`)
    Like,
    /// Equivalent to SQL's `NOT LIKE` (`name-not-lk=foo*`)
    NotLike,
    /// Equivalent to SQL's `IN` (`id-in=1,3,5`)
    In,
    /// Equivalent to SQL's `NOT IN` (`id-not-in=1,3,5`)
    NotIn,
    /// Greater than or equal to (`id-min=5`)
    Min,
    /// Less than or equal to (`id-max=10`)
    Max,
    /// Less than (`id-st=10`)
    SmallerThan,
    /// Greater than (`id-gt=5`)
    GreaterThan,
    /// Match bits (`maturity_option-bitwise-and=5`)
    BitwiseAnd,
}

impl fmt::Display for Operator {
    fn fmt(&self, fmt: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Equals => fmt.write_str(""),
            Self::Not => fmt.write_str("-not"),
            Self::Like => fmt.write_str("-lk"),
            Self::NotLike => fmt.write_str("-not-lk"),
            Self::In => fmt.write_str("-in"),
            Self::NotIn => fmt.write_str("-not-in"),
            Self::Min => fmt.write_str("-min"),
            Self::Max => fmt.write_str("-max"),
            Self::SmallerThan => fmt.write_str("-st"),
            Self::GreaterThan => fmt.write_str("-gt"),
            Self::BitwiseAnd => fmt.write_str("-bitwise-and"),
        }
    }
}

/// Represents a value or a list of values of a filter.
#[derive(Clone, Debug)]
pub enum OneOrMany<T>
where
    T: fmt::Display,
{
    One(T),
    Many(Vec<T>),
}

impl<T: fmt::Display> OneOrMany<T> {
    fn to_string(&self) -> OneOrMany<String> {
        match self {
            Self::One(s) => OneOrMany::One(s.to_string()),
            Self::Many(s) => OneOrMany::Many(s.iter().map(ToString::to_string).collect()),
        }
    }
}

impl<T: fmt::Display> From<T> for OneOrMany<T> {
    fn from(from: T) -> OneOrMany<T> {
        Self::One(from)
    }
}

impl<T: fmt::Display> From<Vec<T>> for OneOrMany<T> {
    fn from(from: Vec<T>) -> OneOrMany<T> {
        Self::Many(from)
    }
}

#[cfg(test)]
mod test {
    use super::prelude::*;

    #[test]
    fn fulltext() {
        let f = Fulltext::contains("foo");
        assert_eq!(f.to_string(), r#"{"_q":"foo"}"#);
    }

    #[test]
    #[allow(dead_code)]
    fn filters() {
        use super::prelude::*;

        filter!(GameId("game_id") => [Eq, Like, In, Cmp, OrderBy]);
        filter!(NameId("name_id") => [Eq, Like, In, Cmp, OrderBy]);
        filter!(BitOption("bit_option") => [Bit]);

        let f = GameId::eq(1);
        assert_eq!(f.to_string(), r#"{"game_id":"1"}"#);

        let f = GameId::eq_any(vec![1, 2]).and(NameId::like("foobar*"));
        assert_eq!(
            f.to_string(),
            r#"{"game_id-in":"1,2","name_id-lk":"foobar*"}"#
        );

        let f = GameId::eq(1).and(GameId::eq(2)).and(GameId::ne(3));
        assert_eq!(f.to_string(), r#"{"game_id":"2","game_id-not":"3"}"#);

        let f = GameId::eq(1).order_by(NameId::asc());
        assert_eq!(f.to_string(), r#"{"game_id":"1","_sort":"name_id"}"#);

        let f = NameId::like("foo*").and(NameId::not_like("bar*"));
        assert_eq!(
            f.to_string(),
            r#"{"name_id-lk":"foo*","name_id-not-lk":"bar*"}"#
        );

        let f = NameId::gt(1).and(NameId::lt(2));
        assert_eq!(f.to_string(), r#"{"name_id-st":"2","name_id-gt":"1"}"#);

        let f = NameId::ge(1).and(NameId::le(2));
        assert_eq!(f.to_string(), r#"{"name_id-min":"1","name_id-max":"2"}"#);

        let f = BitOption::bit_and(1);
        assert_eq!(f.to_string(), r#"{"bit_option-bitwise-and":"1"}"#);

        let f = NameId::desc();
        assert_eq!(f.to_string(), r#"{"_sort":"-name_id"}"#);

        let f = with_limit(10).and(with_limit(20));
        assert_eq!(f.to_string(), r#"{"_limit":20}"#);

        let f = with_offset(10).and(with_offset(20));
        assert_eq!(f.to_string(), r#"{"_offset":20}"#);
    }

    #[test]
    fn custom_filters() {
        use super::prelude::*;
        use super::*;

        filter!(GameId("game_id") => [Eq]);

        let f = GameId::eq(1).and(builder("foo").eq("bar"));
        assert_eq!(f.to_string(), r#"{"foo":"bar","game_id":"1"}"#);

        let f = builder("foo").asc();
        assert_eq!(f.to_string(), r#"{"_sort":"foo"}"#);
    }

    #[test]
    fn std_ops_add() {
        use super::prelude::*;

        let f = Id::eq(1) + Id::eq(2);
        assert_eq!(f.to_string(), r#"{"id":"2"}"#);

        let f = Id::eq(1) + NameId::eq("foo");
        assert_eq!(f.to_string(), r#"{"id":"1","name_id":"foo"}"#);
    }
}

// vim: fdm=marker
