use std::fmt;

use serde_derive::Serialize;

use crate::client::Client;
use crate::request::route::Route;
use crate::request::{Output, RequestBuilder};
use crate::response::ResponseFuture;
use crate::types::id::{CommentId, GameId, ModId};
use crate::types::mods::Comment;

/// Add a comment for a mod.
pub struct AddModComment<'a> {
    http: &'a Client,
    game_id: GameId,
    mod_id: ModId,
    fields: AddModCommentFields<'a>,
}

#[derive(Serialize)]
struct AddModCommentFields<'a> {
    content: &'a str,
    #[serde(skip_serializing_if = "Option::is_none")]
    reply_id: Option<CommentId>,
}

impl<'a> AddModComment<'a> {
    pub(crate) const fn new(
        http: &'a Client,
        game_id: GameId,
        mod_id: ModId,
        content: &'a str,
    ) -> Self {
        Self {
            http,
            game_id,
            mod_id,
            fields: AddModCommentFields {
                content,
                reply_id: None,
            },
        }
    }

    pub const fn reply_id(mut self, reply_id: CommentId) -> Self {
        self.fields.reply_id = Some(reply_id);
        self
    }
}

impl Route for AddModComment<'_> {
    type Params = (GameId, ModId);

    const METHOD: http::Method = http::Method::POST;
    const TOKEN_REQUIRED: bool = true;

    fn params(&self) -> Self::Params {
        (self.game_id, self.mod_id)
    }

    fn path((game_id, mod_id): &Self::Params) -> impl fmt::Display {
        path!("/games/", game_id, "/mods/", mod_id, "/comments")
    }
}

impl IntoFuture for AddModComment<'_> {
    type Output = Output<Comment>;
    type IntoFuture = ResponseFuture<Comment>;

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
        AddModComment<'_>;
        params(GameId::new(1), ModId::new(2))
        route(AddModComment { game_id: GameId::new(1), mod_id: ModId::new(2) })
        path("/games/1/mods/2/comments")
    }
}
