use std::fmt;

use serde_derive::Serialize;

use crate::client::Client;
use crate::request::route::Route;
use crate::request::{Output, RequestBuilder};
use crate::response::ResponseFuture;
use crate::types::files::multipart::UploadSession;
use crate::types::id::{GameId, ModId};

/// Create a session for uploading files in multiple part.
pub struct CreateMultipartUploadSession<'a> {
    http: &'a Client,
    game_id: GameId,
    mod_id: ModId,
    fields: CreateMultipartUploadSessionFields<'a>,
}

#[derive(Serialize)]
struct CreateMultipartUploadSessionFields<'a> {
    filename: &'a str,
    #[serde(skip_serializing_if = "Option::is_none")]
    nonce: Option<&'a str>,
}

impl<'a> CreateMultipartUploadSession<'a> {
    pub(crate) const fn new(
        http: &'a Client,
        game_id: GameId,
        mod_id: ModId,
        filename: &'a str,
    ) -> Self {
        Self {
            http,
            game_id,
            mod_id,
            fields: CreateMultipartUploadSessionFields {
                filename,
                nonce: None,
            },
        }
    }

    /// An optional nonce to provide to prevent duplicate upload sessions
    /// from being created concurrently.
    ///
    /// Maximun 64 characters (Recommended: SHA-256)
    pub const fn nonce(mut self, nonce: &'a str) -> Self {
        self.fields.nonce = Some(nonce);
        self
    }
}

impl Route for CreateMultipartUploadSession<'_> {
    type Params = (GameId, ModId);

    const METHOD: http::Method = http::Method::POST;
    const TOKEN_REQUIRED: bool = true;

    fn params(&self) -> Self::Params {
        (self.game_id, self.mod_id)
    }

    fn path((game_id, mod_id): &Self::Params) -> impl fmt::Display {
        path!("/games/", game_id, "/mods/", mod_id, "/files/multipart")
    }
}

impl IntoFuture for CreateMultipartUploadSession<'_> {
    type Output = Output<UploadSession>;
    type IntoFuture = ResponseFuture<UploadSession>;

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
        CreateMultipartUploadSession<'_>;
        params(GameId::new(1), ModId::new(2))
        route(CreateMultipartUploadSession { game_id: GameId::new(1), mod_id: ModId::new(2) })
        path("/games/1/mods/2/files/multipart")
    }
}
