use std::fmt;

use crate::client::Client;
use crate::request::route::Route;
use crate::request::{Output, RequestBuilder};
use crate::response::{NoContent, ResponseFuture};
use crate::types::files::multipart::UploadId;
use crate::types::id::{GameId, ModId};

pub struct DeleteMultipartUploadSession<'a> {
    http: &'a Client,
    game_id: GameId,
    mod_id: ModId,
    upload_id: UploadId,
}

impl<'a> DeleteMultipartUploadSession<'a> {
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

impl Route for DeleteMultipartUploadSession<'_> {
    type Params = (GameId, ModId, UploadId);

    const METHOD: http::Method = http::Method::DELETE;
    const TOKEN_REQUIRED: bool = true;

    fn params(&self) -> Self::Params {
        (self.game_id, self.mod_id, self.upload_id)
    }

    #[rustfmt::skip]
    fn path((game_id, mod_id, upload_id): &Self::Params) -> impl fmt::Display {
        path!("/games/", game_id, "/mods/", mod_id, "/files/multipart?upload_id=", upload_id)
    }
}

impl IntoFuture for DeleteMultipartUploadSession<'_> {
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
        DeleteMultipartUploadSession<'_>;
        params(GameId::new(1), ModId::new(2), UploadId::nil())
        route(DeleteMultipartUploadSession {
            game_id: GameId::new(1),
            mod_id: ModId::new(2),
            upload_id: UploadId::nil(),
        })
        path("/games/1/mods/2/files/multipart?upload_id=00000000-0000-0000-0000-000000000000")
    }
}
