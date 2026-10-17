use std::fmt;

use serde_derive::Serialize;

use crate::client::Client;
use crate::request::route::Route;
use crate::request::{ArrayParams, Output, RequestBuilder};
use crate::response::{NoContent, ResponseFuture};
use crate::types::id::{GameId, ModId};

/// Delete mod dependencies a mod has selected.
pub struct DeleteModDependencies<'a> {
    http: &'a Client,
    game_id: GameId,
    mod_id: ModId,
    fields: DeleteModDependenciesFields<'a>,
}

#[derive(Serialize)]
struct DeleteModDependenciesFields<'a> {
    #[serde(flatten)]
    dependencies: ArrayParams<'a, ModId>,
}

impl<'a> DeleteModDependenciesFields<'a> {
    const fn new(deps: &'a [ModId]) -> Self {
        Self {
            dependencies: ArrayParams::new("dependencies[]", deps),
        }
    }
}

impl<'a> DeleteModDependencies<'a> {
    pub(crate) const fn new(
        http: &'a Client,
        game_id: GameId,
        mod_id: ModId,
        deps: &'a [ModId],
    ) -> Self {
        Self {
            http,
            game_id,
            mod_id,
            fields: DeleteModDependenciesFields::new(deps),
        }
    }
}

impl Route for DeleteModDependencies<'_> {
    type Params = (GameId, ModId);

    const METHOD: http::Method = http::Method::DELETE;
    const TOKEN_REQUIRED: bool = true;

    fn params(&self) -> Self::Params {
        (self.game_id, self.mod_id)
    }

    fn path((game_id, mod_id): &Self::Params) -> impl fmt::Display {
        path!("/games/", game_id, "/mods/", mod_id, "/dependencies")
    }
}

impl IntoFuture for DeleteModDependencies<'_> {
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
        DeleteModDependencies<'_>;
        params(GameId::new(1), ModId::new(2))
        route(DeleteModDependencies { game_id: GameId::new(1), mod_id: ModId::new(2) })
        path("/games/1/mods/2/dependencies")
    }

    #[test]
    pub fn serialize_fields() {
        let deps = [ModId::new(1), ModId::new(2)];
        let fields = DeleteModDependenciesFields::new(&deps);

        assert_ser_tokens(
            &fields,
            &[
                Token::Map { len: None },
                Token::Str("dependencies[]"),
                Token::U64(1),
                Token::Str("dependencies[]"),
                Token::U64(2),
                Token::MapEnd,
            ],
        );

        let qs = serde_urlencoded::to_string(&fields).unwrap();
        assert_eq!("dependencies%5B%5D=1&dependencies%5B%5D=2", qs);
    }
}
