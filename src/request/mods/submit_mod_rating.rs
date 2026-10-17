use std::fmt;

use serde_derive::Serialize;

use crate::client::Client;
use crate::request::route::Route;
use crate::request::{Output, RequestBuilder};
use crate::response::ResponseFuture;
use crate::types::Message;
use crate::types::id::{GameId, ModId};

/// Submit a positive or negative rating for a mod.
pub struct SubmitModRating<'a> {
    http: &'a Client,
    game_id: GameId,
    mod_id: ModId,
    fields: AddModRatingFields,
}

#[derive(Serialize)]
struct AddModRatingFields {
    rating: i8,
}

impl<'a> SubmitModRating<'a> {
    pub(crate) const fn new(http: &'a Client, game_id: GameId, mod_id: ModId) -> Self {
        Self {
            http,
            game_id,
            mod_id,
            fields: AddModRatingFields { rating: 1 },
        }
    }

    pub const fn positive(mut self) -> Self {
        self.fields.rating = 1;
        self
    }

    pub const fn negative(mut self) -> Self {
        self.fields.rating = -1;
        self
    }

    pub const fn reset(mut self) -> Self {
        self.fields.rating = 0;
        self
    }
}

impl Route for SubmitModRating<'_> {
    type Params = (GameId, ModId);

    const METHOD: http::Method = http::Method::POST;
    const TOKEN_REQUIRED: bool = true;

    fn params(&self) -> Self::Params {
        (self.game_id, self.mod_id)
    }

    fn path((game_id, mod_id): &Self::Params) -> impl fmt::Display {
        path!("/games/", game_id, "/mods/", mod_id, "/ratings")
    }
}

impl IntoFuture for SubmitModRating<'_> {
    type Output = Output<Message>;
    type IntoFuture = ResponseFuture<Message>;

    fn into_future(self) -> Self::IntoFuture {
        match RequestBuilder::from_route2::<Self>(self.params()).form(&self.fields) {
            Ok(req) => self.http.request(req),
            Err(err) => ResponseFuture::failed(err),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    route_test! {
        SubmitModRating<'_>;
        params(GameId::new(1), ModId::new(2))
        route(RateMod { game_id: GameId::new(1), mod_id: ModId::new(2) })
        path("/games/1/mods/2/ratings")
    }
}
