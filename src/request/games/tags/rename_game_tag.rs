use std::fmt;

use serde_derive::Serialize;

use crate::client::Client;
use crate::request::route::Route;
use crate::request::{Output, RequestBuilder};
use crate::response::ResponseFuture;
use crate::types::Message;
use crate::types::id::GameId;

/// Rename an existing tag, updating all mods in the progress.
pub struct RenameGameTag<'a> {
    http: &'a Client,
    game_id: GameId,
    fields: RenameGameTagFields<'a>,
}

#[derive(Serialize)]
struct RenameGameTagFields<'a> {
    from: &'a str,
    to: &'a str,
}

impl<'a> RenameGameTag<'a> {
    pub(crate) const fn new(http: &'a Client, game_id: GameId, from: &'a str, to: &'a str) -> Self {
        Self {
            http,
            game_id,
            fields: RenameGameTagFields { from, to },
        }
    }
}

impl Route for RenameGameTag<'_> {
    type Params = GameId;

    const METHOD: http::Method = http::Method::PUT;
    const TOKEN_REQUIRED: bool = true;

    fn params(&self) -> Self::Params {
        self.game_id
    }

    fn path(game_id: &Self::Params) -> impl fmt::Display {
        path!("/games/", game_id, "/tags/rename")
    }
}

impl IntoFuture for RenameGameTag<'_> {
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
        RenameGameTag<'_>;
        params(GameId::new(1))
        route(RenameGameTags { game_id: GameId::new(1) })
        path("/games/1/tags/rename")
    }
}
