use std::fmt;

use serde_derive::Serialize;

use crate::client::Client;
use crate::request::route::Route;
use crate::request::{Output, RequestBuilder};
use crate::response::ResponseFuture;
use crate::types::id::{CommentId, GameId, ModId};
use crate::types::mods::Comment;

/// Edit a comment for a mod.
pub struct EditModComment<'a> {
    http: &'a Client,
    game_id: GameId,
    mod_id: ModId,
    comment_id: CommentId,
    fields: EditModCommentFields<'a>,
}

#[derive(Serialize)]
struct EditModCommentFields<'a> {
    content: &'a str,
}

impl<'a> EditModComment<'a> {
    pub(crate) const fn new(
        http: &'a Client,
        game_id: GameId,
        mod_id: ModId,
        comment_id: CommentId,
        content: &'a str,
    ) -> Self {
        Self {
            http,
            game_id,
            mod_id,
            comment_id,
            fields: EditModCommentFields { content },
        }
    }
}

impl Route for EditModComment<'_> {
    type Params = (GameId, ModId, CommentId);

    const METHOD: http::Method = http::Method::PUT;
    const TOKEN_REQUIRED: bool = true;

    fn params(&self) -> Self::Params {
        (self.game_id, self.mod_id, self.comment_id)
    }

    #[rustfmt::skip]
    fn path((game_id, mod_id, comment_id): &Self::Params) -> impl fmt::Display {
        path!("/games/", game_id, "/mods/", mod_id, "/comments/", comment_id)
    }
}

impl IntoFuture for EditModComment<'_> {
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
        EditModComment<'_>;
        params(GameId::new(1), ModId::new(2), CommentId::new(3))
        route(EditModComment {
            game_id: GameId::new(1),
            mod_id: ModId::new(2),
            comment_id: CommentId::new(3),
        })
        path("/games/1/mods/2/comments/3")
    }
}
