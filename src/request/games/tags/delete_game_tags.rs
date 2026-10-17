use std::fmt;

use serde_derive::Serialize;

use crate::client::Client;
use crate::request::route::Route;
use crate::request::{ArrayParams, Output, RequestBuilder};
use crate::response::{NoContent, ResponseFuture};
use crate::types::id::GameId;

/// Delete an entire group of tags or individual tags.
pub struct DeleteGameTags<'a> {
    http: &'a Client,
    game_id: GameId,
    fields: DeleteGameTagsFields<'a>,
}

#[derive(Serialize)]
struct DeleteGameTagsFields<'a> {
    name: &'a str,
    #[serde(flatten)]
    tags: ArrayParams<'a, &'a str>,
}

impl<'a> DeleteGameTagsFields<'a> {
    const ALL_TAGS: ArrayParams<'static, &'static str> = ArrayParams::new("tags[]", &[""]);

    const fn new(name: &'a str) -> Self {
        Self {
            name,
            tags: Self::ALL_TAGS,
        }
    }

    const fn set_tags(&mut self, tags: &'a [&'a str]) {
        if tags.is_empty() {
            self.tags = Self::ALL_TAGS;
        } else {
            self.tags = ArrayParams::new("tags[]", tags);
        }
    }
}

impl<'a> DeleteGameTags<'a> {
    pub(crate) const fn new(http: &'a Client, game_id: GameId, name: &'a str) -> Self {
        Self {
            http,
            game_id,
            fields: DeleteGameTagsFields::new(name),
        }
    }

    pub const fn tags(mut self, tags: &'a [&'a str]) -> Self {
        self.fields.set_tags(tags);
        self
    }
}

impl Route for DeleteGameTags<'_> {
    type Params = GameId;

    const METHOD: http::Method = http::Method::DELETE;
    const TOKEN_REQUIRED: bool = true;

    fn params(&self) -> Self::Params {
        self.game_id
    }

    fn path(game_id: &Self::Params) -> impl fmt::Display {
        path!("/games/", game_id, "/tags")
    }
}

impl IntoFuture for DeleteGameTags<'_> {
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
        DeleteGameTags<'_>;
        params(GameId::new(1))
        route(DeleteGameTags { game_id: GameId::new(1) })
        path("/games/1/tags")
    }

    #[test]
    pub fn serialize_fields() {
        let mut fields = DeleteGameTagsFields::new("aaa");
        fields.set_tags(&["bbb", "ccc"]);

        assert_ser_tokens(
            &fields,
            &[
                Token::Map { len: None },
                Token::Str("name"),
                Token::Str("aaa"),
                Token::Str("tags[]"),
                Token::Str("bbb"),
                Token::Str("tags[]"),
                Token::Str("ccc"),
                Token::MapEnd,
            ],
        );

        let qs = serde_urlencoded::to_string(&fields).unwrap();
        assert_eq!("name=aaa&tags%5B%5D=bbb&tags%5B%5D=ccc", qs);
    }

    #[test]
    pub fn serialize_fields_all_tags() {
        let fields = DeleteGameTagsFields::new("aaa");

        assert_ser_tokens(
            &fields,
            &[
                Token::Map { len: None },
                Token::Str("name"),
                Token::Str("aaa"),
                Token::Str("tags[]"),
                Token::Str(""),
                Token::MapEnd,
            ],
        );

        let qs = serde_urlencoded::to_string(&fields).unwrap();
        assert_eq!("name=aaa&tags%5B%5D=", qs);
    }
}
