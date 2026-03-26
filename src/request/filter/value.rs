use std::fmt;

/// Represents a value or a list of values of a filter.
#[derive(Clone, Debug)]
pub struct Value<T> {
    inner: Inner<T>,
}

#[derive(Clone, Debug)]
enum Inner<T> {
    One(T),
    Many(Vec<T>),
}

impl<T: fmt::Display> Value<T> {
    pub(crate) fn to_string(&self) -> Value<String> {
        Value {
            inner: match &self.inner {
                Inner::One(v) => Inner::One(v.to_string()),
                Inner::Many(v) => Inner::Many(v.iter().map(ToString::to_string).collect()),
            },
        }
    }
}

impl<T: fmt::Display> From<T> for Value<T> {
    fn from(value: T) -> Self {
        Self {
            inner: Inner::One(value),
        }
    }
}

impl<T: fmt::Display> From<Vec<T>> for Value<T> {
    fn from(value: Vec<T>) -> Self {
        Self {
            inner: Inner::Many(value),
        }
    }
}

impl serde::ser::Serialize for Value<String> {
    fn serialize<S>(&self, serializer: S) -> Result<S::Ok, S::Error>
    where
        S: serde::ser::Serializer,
    {
        match &self.inner {
            Inner::One(v) => serializer.serialize_str(v),
            Inner::Many(values) => {
                let mut v = String::new();
                let mut it = values.iter().peekable();
                while let Some(s) = it.next() {
                    v.push_str(s);
                    if it.peek().is_some() {
                        v.push(',');
                    }
                }
                serializer.serialize_str(&v)
            }
        }
    }
}
