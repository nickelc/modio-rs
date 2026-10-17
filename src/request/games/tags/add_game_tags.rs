use std::fmt;

use serde_derive::Serialize;

use crate::client::Client;
use crate::request::route::Route;
use crate::request::{ArrayParams, Output, RequestBuilder};
use crate::response::ResponseFuture;
use crate::types::Message;
use crate::types::games::TagType;
use crate::types::id::GameId;

/// Add tags which can by applied to mod profiles.
pub struct AddGameTags<'a> {
    http: &'a Client,
    game_id: GameId,
    fields: AddGameTagsFields<'a>,
}

#[derive(Serialize)]
struct AddGameTagsFields<'a> {
    name: &'a str,
    #[serde(rename = "type")]
    kind: TagType,
    #[serde(skip_serializing_if = "Option::is_none")]
    hidden: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    locked: Option<bool>,
    #[serde(flatten)]
    tags: ArrayParams<'a, &'a str>,
}

impl<'a> AddGameTagsFields<'a> {
    const fn new(name: &'a str, kind: TagType, tags: &'a [&'a str]) -> Self {
        Self {
            name,
            kind,
            hidden: None,
            locked: None,
            tags: ArrayParams::new("tags[]", tags),
        }
    }
}

impl<'a> AddGameTags<'a> {
    pub(crate) const fn new(
        http: &'a Client,
        game_id: GameId,
        name: &'a str,
        kind: TagType,
        tags: &'a [&'a str],
    ) -> Self {
        Self {
            http,
            game_id,
            fields: AddGameTagsFields::new(name, kind, tags),
        }
    }

    pub const fn hidden(mut self, hidden: bool) -> Self {
        self.fields.hidden = Some(hidden);
        self
    }

    pub const fn locked(mut self, locked: bool) -> Self {
        self.fields.locked = Some(locked);
        self
    }
}

impl Route for AddGameTags<'_> {
    type Params = GameId;

    const METHOD: http::Method = http::Method::POST;
    const TOKEN_REQUIRED: bool = true;

    fn params(&self) -> Self::Params {
        self.game_id
    }

    fn path(game_id: &Self::Params) -> impl fmt::Display {
        path!("/games/", game_id, "/tags")
    }
}

impl IntoFuture for AddGameTags<'_> {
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
    use serde_test::{Token, assert_ser_tokens};

    use super::*;

    route_test! {
        AddGameTags<'_>;
        params(GameId::new(1))
        route(AddGameTags { game_id: GameId::new(1) })
        path("/games/1/tags")
    }

    #[test]
    pub fn serialize_fields() {
        let fields = AddGameTagsFields::new("aaa", TagType::Checkboxes, &["bbb", "ccc"]);

        assert_ser_tokens(
            &fields,
            &[
                Token::Map { len: None },
                Token::Str("name"),
                Token::Str("aaa"),
                Token::Str("type"),
                Token::UnitVariant {
                    name: "TagType",
                    variant: "checkboxes",
                },
                Token::Str("tags[]"),
                Token::Str("bbb"),
                Token::Str("tags[]"),
                Token::Str("ccc"),
                Token::MapEnd,
            ],
        );

        let qs = serde_urlencoded::to_string(&fields).unwrap();
        assert_eq!("name=aaa&type=checkboxes&tags%5B%5D=bbb&tags%5B%5D=ccc", qs);
    }
}
