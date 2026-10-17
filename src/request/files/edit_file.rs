use std::fmt;

use serde_derive::Serialize;

use crate::client::Client;
use crate::request::route::Route;
use crate::request::{Output, RequestBuilder};
use crate::response::ResponseFuture;
use crate::types::files::File;
use crate::types::id::{FileId, GameId, ModId};

/// Edit the details of a modfile.
pub struct EditFile<'a> {
    http: &'a Client,
    game_id: GameId,
    mod_id: ModId,
    file_id: FileId,
    fields: EditFileFields<'a>,
}

#[derive(Serialize)]
struct EditFileFields<'a> {
    #[serde(skip_serializing_if = "Option::is_none")]
    active: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    changelog: Option<&'a str>,
    #[serde(skip_serializing_if = "Option::is_none")]
    metadata_blob: Option<&'a str>,
    #[serde(skip_serializing_if = "Option::is_none")]
    version: Option<&'a str>,
}

impl<'a> EditFile<'a> {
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
            fields: EditFileFields {
                active: None,
                changelog: None,
                metadata_blob: None,
                version: None,
            },
        }
    }

    pub const fn active(mut self, active: bool) -> Self {
        self.fields.active = Some(active);
        self
    }

    pub const fn changelog(mut self, changelog: &'a str) -> Self {
        self.fields.changelog = Some(changelog);
        self
    }

    pub const fn metadata_blob(mut self, metadata: &'a str) -> Self {
        self.fields.metadata_blob = Some(metadata);
        self
    }

    pub const fn version(mut self, version: &'a str) -> Self {
        self.fields.version = Some(version);
        self
    }
}

impl Route for EditFile<'_> {
    type Params = (GameId, ModId, FileId);

    const METHOD: http::Method = http::Method::PUT;
    const TOKEN_REQUIRED: bool = true;

    fn params(&self) -> Self::Params {
        (self.game_id, self.mod_id, self.file_id)
    }

    fn path((game_id, mod_id, file_id): &Self::Params) -> impl fmt::Display {
        path!("/games/", game_id, "/mods/", mod_id, "/files/", file_id)
    }
}

impl IntoFuture for EditFile<'_> {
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
        EditFile<'_>;
        params(GameId::new(1), ModId::new(2), FileId::new(3))
        route(EditFile {
            game_id: GameId::new(1),
            mod_id: ModId::new(2),
            file_id: FileId::new(3),
        })
        path("/games/1/mods/2/files/3")
    }
}
