use std::fmt;

use crate::client::Client;
use crate::request::route::Route;
use crate::request::{Output, RequestBuilder};
use crate::response::ResponseFuture;
use crate::types::files::multipart::{UploadId, UploadSession};
use crate::types::id::{GameId, ModId};

pub struct CompleteMultipartUploadSession<'a> {
    http: &'a Client,
    game_id: GameId,
    mod_id: ModId,
    upload_id: UploadId,
}

impl<'a> CompleteMultipartUploadSession<'a> {
    pub(crate) const fn new(
        http: &'a Client,
        game_id: GameId,
        mod_id: ModId,
        upload_id: UploadId,
    ) -> Self {
        Self {
            http,
            game_id,
            mod_id,
            upload_id,
        }
    }
}

impl Route for CompleteMultipartUploadSession<'_> {
    type Params = (GameId, ModId, UploadId);

    const METHOD: http::Method = http::Method::POST;
    const TOKEN_REQUIRED: bool = true;

    fn params(&self) -> Self::Params {
        (self.game_id, self.mod_id, self.upload_id)
    }

    #[rustfmt::skip]
    fn path((game_id, mod_id, upload_id): &Self::Params) -> impl fmt::Display {
        path!("/games/", game_id, "/mods/", mod_id, "/files/multipart/complete?upload_id=", upload_id)
    }
}

impl IntoFuture for CompleteMultipartUploadSession<'_> {
    type Output = Output<UploadSession>;
    type IntoFuture = ResponseFuture<UploadSession>;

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
        CompleteMultipartUploadSession<'_>;
        params(GameId::new(1), ModId::new(2), UploadId::nil())
        route(CompleteMultipartUploadSession {
            game_id: GameId::new(1),
            mod_id: ModId::new(2),
            upload_id: UploadId::nil(),
        })
        path("/games/1/mods/2/files/multipart/complete?upload_id=00000000-0000-0000-0000-000000000000")
    }
}
