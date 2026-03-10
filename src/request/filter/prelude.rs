//! A `prelude` for using common filters and importing traits.
//! ```
//! use modio::request::filter::prelude::*;
//! ```

pub use super::BitwiseAnd;
pub use super::Cmp;
pub use super::Contains;
pub use super::Eq;
pub use super::In;
pub use super::Like;
pub use super::OrderBy;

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
