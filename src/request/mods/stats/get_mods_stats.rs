use std::fmt;

use crate::client::Client;
use crate::request::route::Route;
use crate::request::{Filter, Output, RequestBuilder, Route as Route2};
use crate::response::ResponseFuture;
use crate::types::List;
use crate::types::id::GameId;
use crate::types::mods::Statistics;
use crate::util::{Paginate, Paginator};

/// Get all mod stats for mods of a game.
pub struct GetModsStats<'a> {
    http: &'a Client,
    game_id: GameId,
    filter: Option<Filter>,
}

impl<'a> GetModsStats<'a> {
    pub(crate) const fn new(http: &'a Client, game_id: GameId) -> Self {
        Self {
            http,
            game_id,
            filter: None,
        }
    }

    /// Set the filter for the request.
    ///
    /// See [Filters and sorting](super::filters).
    pub fn filter(mut self, filter: Filter) -> Self {
        self.filter = Some(filter);
        self
    }
}

impl Route for GetModsStats<'_> {
    type Params = GameId;

    const METHOD: http::Method = http::Method::GET;
    const TOKEN_REQUIRED: bool = false;

    fn params(&self) -> Self::Params {
        self.game_id
    }

    fn path(game_id: &Self::Params) -> impl fmt::Display {
        path!("/games/", game_id, "/mods/stats")
    }
}

impl IntoFuture for GetModsStats<'_> {
    type Output = Output<List<Statistics>>;
    type IntoFuture = ResponseFuture<List<Statistics>>;

    fn into_future(self) -> Self::IntoFuture {
        let mut builder = RequestBuilder::from_route2::<Self>(self.params());
        if let Some(filter) = self.filter {
            builder = builder.filter(filter);
        }
        match builder.empty() {
            Ok(req) => self.http.request(req),
            Err(err) => ResponseFuture::failed(err),
        }
    }
}

impl<'a> Paginate<'a> for GetModsStats<'a> {
    type Output = Statistics;

    fn paged(&'a self) -> Paginator<'a, Self::Output> {
        let route = Route2::GetModsStats {
            game_id: self.game_id,
        };
        Paginator::new(self.http, route, self.filter.clone())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    route_test! {
        GetModsStats<'_>;
        params(GameId::new(1))
        route(GetModsStats { game_id: GameId::new(1) })
        path("/games/1/mods/stats")
    }
}
