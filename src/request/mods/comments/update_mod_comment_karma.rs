use std::fmt;

use serde_derive::Serialize;

use crate::client::Client;
use crate::request::route::Route;
use crate::request::{Output, RequestBuilder};
use crate::response::ResponseFuture;
use crate::types::id::{CommentId, GameId, ModId};
use crate::types::mods::Comment;

/// Update the Karma rating in single increments or decrements for a mod comment.
pub struct UpdateModCommentKarma<'a> {
    http: &'a Client,
    game_id: GameId,
    mod_id: ModId,
    comment_id: CommentId,
    fields: UpdateModCommentKarmaFields,
}

#[derive(Serialize)]
struct UpdateModCommentKarmaFields {
    karma: i8,
}

impl<'a> UpdateModCommentKarma<'a> {
    pub(crate) const fn new(
        http: &'a Client,
        game_id: GameId,
        mod_id: ModId,
        comment_id: CommentId,
    ) -> Self {
        Self {
            http,
            game_id,
            mod_id,
            comment_id,
            fields: UpdateModCommentKarmaFields { karma: 1 },
        }
    }

    pub const fn positive(mut self) -> Self {
        self.fields.karma = 1;
        self
    }

    pub const fn negative(mut self) -> Self {
        self.fields.karma = -1;
        self
    }
}

impl Route for UpdateModCommentKarma<'_> {
    type Params = (GameId, ModId, CommentId);

    const METHOD: http::Method = http::Method::POST;
    const TOKEN_REQUIRED: bool = true;

    fn params(&self) -> Self::Params {
        (self.game_id, self.mod_id, self.comment_id)
    }

    #[rustfmt::skip]
    fn path((game_id, mod_id, comment_id): &Self::Params) -> impl fmt::Display {
        path!("/games/", game_id, "/mods/", mod_id, "/comments/", comment_id, "/karma")
    }
}

impl IntoFuture for UpdateModCommentKarma<'_> {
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
        UpdateModCommentKarma<'_>;
        params(GameId::new(1), ModId::new(2), CommentId::new(3))
        route(UpdateModCommentKarma {
            game_id: GameId::new(1),
            mod_id: ModId::new(2),
            comment_id: CommentId::new(3),
        })
        path("/games/1/mods/2/comments/3/karma")
    }
}
