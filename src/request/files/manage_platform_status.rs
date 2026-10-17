use std::fmt;

use serde_derive::Serialize;

use crate::client::Client;
use crate::request::route::Route;
use crate::request::{Output, RequestBuilder};
use crate::response::ResponseFuture;
use crate::types::TargetPlatform;
use crate::types::files::File;
use crate::types::id::{FileId, GameId, ModId};

/// Manage the platform status of a particular modfile.
pub struct ManagePlatformStatus<'a> {
    http: &'a Client,
    game_id: GameId,
    mod_id: ModId,
    file_id: FileId,
    fields: ManagePlatformStatusFields<'a>,
}

#[derive(Serialize)]
struct ManagePlatformStatusFields<'a> {
    #[serde(skip_serializing_if = "Option::is_none")]
    approved: Option<&'a [TargetPlatform]>,
    #[serde(skip_serializing_if = "Option::is_none")]
    denied: Option<&'a [TargetPlatform]>,
}

impl<'a> ManagePlatformStatus<'a> {
    pub(crate) const fn new(
        http: &'a Client,
        game_id: GameId,
        mod_id: ModId,
        file_id: FileId,
    ) -> Self {
        Self {
            http,
            game_id,
            mod_id,
            file_id,
            fields: ManagePlatformStatusFields {
                approved: None,
                denied: None,
            },
        }
    }
}

impl Route for ManagePlatformStatus<'_> {
    type Params = (GameId, ModId, FileId);

    const METHOD: http::Method = http::Method::POST;
    const TOKEN_REQUIRED: bool = true;

    fn params(&self) -> Self::Params {
        (self.game_id, self.mod_id, self.file_id)
    }

    #[rustfmt::skip]
    fn path((game_id, mod_id, file_id): &Self::Params) -> impl fmt::Display {
        path!("/games/", game_id, "/mods/", mod_id, "/files/", file_id, "/platforms")
    }
}

impl IntoFuture for ManagePlatformStatus<'_> {
    type Output = Output<File>;
    type IntoFuture = ResponseFuture<File>;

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
        ManagePlatformStatus<'_>;
        params(GameId::new(1), ModId::new(2), FileId::new(3))
        route(ManagePlatformStatus {
            game_id: GameId::new(1),
            mod_id: ModId::new(2),
            file_id: FileId::new(3),
        })
        path("/games/1/mods/2/files/3/platforms")
    }
}
