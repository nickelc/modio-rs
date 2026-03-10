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
