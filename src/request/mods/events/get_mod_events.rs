use std::fmt;

use crate::client::Client;
use crate::request::route::Route;
use crate::request::{Filter, Output, RequestBuilder, Route as Route2};
use crate::response::ResponseFuture;
use crate::types::List;
use crate::types::id::{GameId, ModId};
use crate::types::mods::Event;
use crate::util::{Paginate, Paginator};

/// Get the event log for a mod.
pub struct GetModEvents<'a> {
    http: &'a Client,
    game_id: GameId,
    mod_id: ModId,
    filter: Option<Filter>,
}

impl<'a> GetModEvents<'a> {
    pub(crate) const fn new(http: &'a Client, game_id: GameId, mod_id: ModId) -> Self {
        Self {
            http,
            game_id,
            mod_id,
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

impl Route for GetModEvents<'_> {
    type Params = (GameId, ModId);

    const METHOD: http::Method = http::Method::GET;
    const TOKEN_REQUIRED: bool = false;

    fn params(&self) -> Self::Params {
        (self.game_id, self.mod_id)
    }

    fn path((game_id, mod_id): &Self::Params) -> impl fmt::Display {
        path!("/games/", game_id, "/mods/", mod_id, "/events")
    }
}

impl IntoFuture for GetModEvents<'_> {
    type Output = Output<List<Event>>;
    type IntoFuture = ResponseFuture<List<Event>>;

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

impl<'a> Paginate<'a> for GetModEvents<'a> {
    type Output = Event;

    fn paged(&'a self) -> Paginator<'a, Self::Output> {
        let route = Route2::GetModEvents {
            game_id: self.game_id,
            mod_id: self.mod_id,
        };
        Paginator::new(self.http, route, self.filter.clone())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    route_test! {
        GetModEvents<'_>;
        params(GameId::new(1), ModId::new(2))
        route(GetModEvents { game_id: GameId::new(1), mod_id: ModId::new(2) })
        path("/games/1/mods/2/events")
    }
}
