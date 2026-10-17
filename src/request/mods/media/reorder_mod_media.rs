use std::fmt;

use serde_derive::Serialize;

use crate::client::Client;
use crate::request::route::Route;
use crate::request::{ArrayParams, Output, RequestBuilder};
use crate::response::{NoContent, ResponseFuture};
use crate::types::id::{GameId, ModId};

/// Reorder images, sketchfab or youtube links from a mod profile.
pub struct ReorderModMedia<'a> {
    http: &'a Client,
    game_id: GameId,
    mod_id: ModId,
    fields: ReorderModMediaFields<'a>,
}

#[derive(Serialize)]
struct ReorderModMediaFields<'a> {
    #[serde(flatten, skip_serializing_if = "Option::is_none")]
    images: Option<ArrayParams<'a, &'a str>>,
    #[serde(flatten, skip_serializing_if = "Option::is_none")]
    youtube: Option<ArrayParams<'a, &'a str>>,
    #[serde(flatten, skip_serializing_if = "Option::is_none")]
    sketchfab: Option<ArrayParams<'a, &'a str>>,
}

impl<'a> ReorderModMediaFields<'a> {
    const fn set_images(&mut self, images: &'a [&'a str]) {
        self.images = Some(ArrayParams::new("images[]", images));
    }

    const fn set_youtube(&mut self, youtube: &'a [&'a str]) {
        self.youtube = Some(ArrayParams::new("youtube[]", youtube));
    }

    const fn set_sketchfab(&mut self, sketchfab: &'a [&'a str]) {
        self.sketchfab = Some(ArrayParams::new("sketchfab[]", sketchfab));
    }
}

impl<'a> ReorderModMedia<'a> {
    pub(crate) const fn new(http: &'a Client, game_id: GameId, mod_id: ModId) -> Self {
        Self {
            http,
            game_id,
            mod_id,
            fields: ReorderModMediaFields {
                images: None,
                youtube: None,
                sketchfab: None,
            },
        }
    }

    pub const fn images(mut self, images: &'a [&'a str]) -> Self {
        self.fields.set_images(images);
        self
    }

    pub const fn youtube(mut self, youtube: &'a [&'a str]) -> Self {
        self.fields.set_youtube(youtube);
        self
    }

    pub const fn sketchfab(mut self, sketchfab: &'a [&'a str]) -> Self {
        self.fields.set_sketchfab(sketchfab);
        self
    }
}

impl Route for ReorderModMedia<'_> {
    type Params = (GameId, ModId);

    const METHOD: http::Method = http::Method::PUT;
    const TOKEN_REQUIRED: bool = true;

    fn params(&self) -> Self::Params {
        (self.game_id, self.mod_id)
    }

    fn path((game_id, mod_id): &Self::Params) -> impl fmt::Display {
        path!("/games/", game_id, "/mods/", mod_id, "/media/reorder")
    }
}

impl IntoFuture for ReorderModMedia<'_> {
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
        ReorderModMedia<'_>;
        params(GameId::new(1), ModId::new(2))
        route(ReorderModMedia { game_id: GameId::new(1), mod_id: ModId::new(2) })
        path("/games/1/mods/2/media/reorder")
    }

    #[test]
    pub fn serialize_fields() {
        let mut fields = ReorderModMediaFields {
            images: None,
            youtube: None,
            sketchfab: None,
        };
        fields.set_images(&["aaa", "bbb"]);
        fields.set_sketchfab(&["ccc", "ddd"]);

        assert_ser_tokens(
            &fields,
            &[
                Token::Map { len: None },
                Token::Str("images[]"),
                Token::Str("aaa"),
                Token::Str("images[]"),
                Token::Str("bbb"),
                Token::Str("sketchfab[]"),
                Token::Str("ccc"),
                Token::Str("sketchfab[]"),
                Token::Str("ddd"),
                Token::MapEnd,
            ],
        );

        let qs = serde_urlencoded::to_string(&fields).unwrap();
        assert_eq!(
            "images%5B%5D=aaa&images%5B%5D=bbb&sketchfab%5B%5D=ccc&sketchfab%5B%5D=ddd",
            qs
        );
    }
}
