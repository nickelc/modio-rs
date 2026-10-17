use std::fmt;

use crate::client::Client;
use crate::request::route::Route;
use crate::request::{Output, RequestBuilder};
use crate::response::{NoContent, ResponseFuture};
use crate::types::id::{CommentId, GameId, ModId};

/// Delete a comment from a mod profile.
pub struct DeleteModComment<'a> {
    http: &'a Client,
    game_id: GameId,
    mod_id: ModId,
    comment_id: CommentId,
}

impl<'a> DeleteModComment<'a> {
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
        }
    }
}

impl Route for DeleteModComment<'_> {
    type Params = (GameId, ModId, CommentId);

    const METHOD: http::Method = http::Method::DELETE;
    const TOKEN_REQUIRED: bool = true;

    fn params(&self) -> Self::Params {
        (self.game_id, self.mod_id, self.comment_id)
    }

    #[rustfmt::skip]
    fn path((game_id, mod_id, comment_id): &Self::Params) -> impl fmt::Display {
        path!("/games/", game_id, "/mods/", mod_id, "/comments/", comment_id)
    }
}

impl IntoFuture for DeleteModComment<'_> {
    type Output = Output<NoContent>;
    type IntoFuture = ResponseFuture<NoContent>;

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
        DeleteModComment<'_>;
        params(GameId::new(1), ModId::new(2), CommentId::new(3))
        route(DeleteModComment {
            game_id: GameId::new(1),
            mod_id: ModId::new(2),
            comment_id: CommentId::new(3),
        })
        path("/games/1/mods/2/comments/3")
    }
}
