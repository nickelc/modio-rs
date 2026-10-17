use std::fmt;

use crate::client::Client;
use crate::request::route::Route;
use crate::request::{Output, RequestBuilder};
use crate::response::ResponseFuture;
use crate::types::games::Statistics;
use crate::types::id::GameId;

/// Get game stats for a game.
pub struct GetGameStats<'a> {
    http: &'a Client,
    game_id: GameId,
}

impl<'a> GetGameStats<'a> {
    pub(crate) const fn new(http: &'a Client, game_id: GameId) -> Self {
        Self { http, game_id }
    }
}

impl Route for GetGameStats<'_> {
    type Params = GameId;

    const METHOD: http::Method = http::Method::GET;
    const TOKEN_REQUIRED: bool = false;

    fn params(&self) -> Self::Params {
        self.game_id
    }

    fn path(game_id: &Self::Params) -> impl fmt::Display {
        path!("/games/", game_id, "/stats")
    }
}

impl IntoFuture for GetGameStats<'_> {
    type Output = Output<Statistics>;
    type IntoFuture = ResponseFuture<Statistics>;

    fn into_future(self) -> Self::IntoFuture {
        match RequestBuilder::from_route2::<Self>(self.params()).empty() {
            Ok(req) => self.http.request(req),
            Err(err) => ResponseFuture::failed(err),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    route_test! {
        GetGameStats<'_>;
        params(GameId::new(1))
        route(GetGameStats { game_id: GameId::new(1) })
        path("/games/1/stats")
    }
}
