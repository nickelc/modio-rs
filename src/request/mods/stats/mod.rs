mod get_mod_stats;
mod get_mods_stats;

pub use get_mod_stats::GetModStats;
pub use get_mods_stats::GetModsStats;

/// Mod statistics filters & sorting
///
/// # Filters
/// - `ModId`
/// - `Popularity`
/// - `Downloads`
/// - `Subscribers`
/// - `RatingsPositive`
/// - `RatingsNegative`
///
/// # Sorting
/// - `ModId`
/// - `Popularity`
/// - `Downloads`
/// - `Subscribers`
/// - `RatingsPositive`
/// - `RatingsNegative`
///
/// # Example
/// ```
/// use modio::request::filter::prelude::*;
/// use modio::request::mods::stats::filters::{ModId, Popularity};
///
/// let filter = ModId::_in(vec![1, 2]).order_by(Popularity::desc());
/// ```
#[rustfmt::skip]
pub mod filters {
    #[doc(inline)]
    pub use crate::request::filter::prelude::ModId;

    filter!(Popularity, "popularity_rank_position", Eq, NotEq, In, Cmp, OrderBy);
    filter!(Downloads, "downloads_total", Eq, NotEq, In, Cmp, OrderBy);
    filter!(Subscribers, "subscribers_total", Eq, NotEq, In, Cmp, OrderBy);
    filter!(RatingsPositive, "ratings_positive", Eq, NotEq, In, Cmp, OrderBy);
    filter!(RatingsNegative, "ratings_negative", Eq, NotEq, In, Cmp, OrderBy);
}
