use std::fmt;

use crate::client::Client;
use crate::request::route::Route;
use crate::request::{Output, RequestBuilder, Route as Route2};
use crate::response::ResponseFuture;
use crate::types::List;
use crate::types::id::{GameId, ModId};
use crate::types::mods::Dependant;
use crate::util::{Paginate, Paginator};

/// Get all mods depending a mod.
pub struct GetModDependants<'a> {
    http: &'a Client,
    game_id: GameId,
    mod_id: ModId,
}

impl<'a> GetModDependants<'a> {
    pub(crate) const fn new(http: &'a Client, game_id: GameId, mod_id: ModId) -> Self {
        Self {
            http,
            game_id,
            mod_id,
        }
    }
}

impl Route for GetModDependants<'_> {
    type Params = (GameId, ModId);

    const METHOD: http::Method = http::Method::GET;
    const TOKEN_REQUIRED: bool = false;

    fn params(&self) -> Self::Params {
        (self.game_id, self.mod_id)
    }

    fn path((game_id, mod_id): &Self::Params) -> impl fmt::Display {
        path!("/games/", game_id, "/mods/", mod_id, "/dependants")
    }
}

impl IntoFuture for GetModDependants<'_> {
    type Output = Output<List<Dependant>>;
    type IntoFuture = ResponseFuture<List<Dependant>>;

    fn into_future(self) -> Self::IntoFuture {
        match RequestBuilder::from_route2::<Self>(self.params()).empty() {
            Ok(req) => self.http.request(req),
            Err(err) => ResponseFuture::failed(err),
        }
    }
}

impl<'a> Paginate<'a> for GetModDependants<'a> {
    type Output = Dependant;

    fn paged(&'a self) -> Paginator<'a, Self::Output> {
        let route = Route2::GetModDependants {
            game_id: self.game_id,
            mod_id: self.mod_id,
        };
        Paginator::new(self.http, route, None)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    route_test! {
        GetModDependants<'_>;
        params(GameId::new(1), ModId::new(2))
        route(GetModDependants { game_id: GameId::new(1), mod_id: ModId::new(2) })
        path("/games/1/mods/2/dependants")
    }
}
