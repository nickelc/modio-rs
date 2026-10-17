use std::fmt;

use serde_derive::Serialize;

use crate::client::Client;
use crate::request::route::Route;
use crate::request::{ArrayParams, Output, RequestBuilder};
use crate::response::{NoContent, ResponseFuture};
use crate::types::id::{GameId, ModId};

/// Delete tags from a mod profile.
pub struct DeleteModTags<'a> {
    http: &'a Client,
    game_id: GameId,
    mod_id: ModId,
    fields: DeleteModTagsFields<'a>,
}

#[derive(Serialize)]
struct DeleteModTagsFields<'a> {
    #[serde(flatten)]
    tags: ArrayParams<'a, &'a str>,
}

impl<'a> DeleteModTagsFields<'a> {
    const fn new(tags: &'a [&'a str]) -> Self {
        Self {
            tags: ArrayParams::new("tags[]", tags),
        }
    }
}

impl<'a> DeleteModTags<'a> {
    pub(crate) const fn new(
        http: &'a Client,
        game_id: GameId,
        mod_id: ModId,
        tags: &'a [&'a str],
    ) -> Self {
        Self {
            http,
            game_id,
            mod_id,
            fields: DeleteModTagsFields::new(tags),
        }
    }
}

impl Route for DeleteModTags<'_> {
    type Params = (GameId, ModId);

    const METHOD: http::Method = http::Method::DELETE;
    const TOKEN_REQUIRED: bool = true;

    fn params(&self) -> Self::Params {
        (self.game_id, self.mod_id)
    }

    fn path((game_id, mod_id): &Self::Params) -> impl fmt::Display {
        path!("/games/", game_id, "/mods/", mod_id, "/tags")
    }
}

impl IntoFuture for DeleteModTags<'_> {
    type Output = Output<NoContent>;
    type IntoFuture = ResponseFuture<NoContent>;

    fn into_future(self) -> Self::IntoFuture {
        match RequestBuilder::from_route2::<Self>(self.params()).form(&self.fields) {
            Ok(req) => self.http.request(req),
            Err(err) => ResponseFuture::failed(err),
        }
    }
}

#[cfg(test)]
mod tests {
    use serde_test::{Token, assert_ser_tokens};

    use super::*;

    route_test! {
        DeleteModTags<'_>;
        params(GameId::new(1), ModId::new(2))
        route(DeleteModTags { game_id: GameId::new(1), mod_id: ModId::new(2) })
        path("/games/1/mods/2/tags")
    }

    #[test]
    pub fn serialize_fields() {
        let fields = DeleteModTagsFields::new(&["aaa", "bbb"]);

        assert_ser_tokens(
            &fields,
            &[
                Token::Map { len: None },
                Token::Str("tags[]"),
                Token::Str("aaa"),
                Token::Str("tags[]"),
                Token::Str("bbb"),
                Token::MapEnd,
            ],
        );

        let qs = serde_urlencoded::to_string(&fields).unwrap();
        assert_eq!("tags%5B%5D=aaa&tags%5B%5D=bbb", qs);
    }
}
