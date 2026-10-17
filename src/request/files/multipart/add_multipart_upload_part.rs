use std::fmt;

use bytes::Bytes;
use futures_util::TryStream;
use http::header::CONTENT_RANGE;

use crate::client::Client;
use crate::request::route::Route;
use crate::request::{Output, RequestBuilder};
use crate::response::ResponseFuture;
use crate::types::files::multipart::{UploadId, UploadPart};
use crate::types::id::{GameId, ModId};

pub struct AddMultipartUploadPart<'a, S> {
    http: &'a Client,
    game_id: GameId,
    mod_id: ModId,
    upload_id: UploadId,
    range: ContentRange,
    stream: S,
}

#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub struct ContentRange {
    pub start: u64,
    pub end: u64,
    pub total: u64,
}

impl<'a, S> AddMultipartUploadPart<'a, S> {
    pub(crate) const fn new(
        http: &'a Client,
        game_id: GameId,
        mod_id: ModId,
        upload_id: UploadId,
        range: ContentRange,
        stream: S,
    ) -> Self
    where
        S: TryStream + Send + 'static,
        S::Ok: Into<Bytes>,
        S::Error: Into<Box<dyn std::error::Error + Send + Sync>>,
    {
        Self {
            http,
            game_id,
            mod_id,
            upload_id,
            range,
            stream,
        }
    }
}

impl fmt::Display for ContentRange {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "bytes {}-{}/{}", self.start, self.end, self.total)
    }
}

impl<S> Route for AddMultipartUploadPart<'_, S> {
    type Params = (GameId, ModId, UploadId);

    const METHOD: http::Method = http::Method::PUT;
    const TOKEN_REQUIRED: bool = true;

    fn params(&self) -> Self::Params {
        (self.game_id, self.mod_id, self.upload_id)
    }

    #[rustfmt::skip]
    fn path((game_id, mod_id, upload_id): &Self::Params) -> impl fmt::Display {
        path!("/games/", game_id, "/mods/", mod_id, "/files/multipart?upload_id=", upload_id)
    }
}

impl<S> IntoFuture for AddMultipartUploadPart<'_, S>
where
    S: TryStream + Send + 'static,
    S::Ok: Into<Bytes>,
    S::Error: Into<Box<dyn std::error::Error + Send + Sync>>,
{
    type Output = Output<UploadPart>;
    type IntoFuture = ResponseFuture<UploadPart>;

    fn into_future(self) -> Self::IntoFuture {
        let range = self.range.to_string();
        let builder =
            RequestBuilder::from_route2::<Self>(self.params()).header(CONTENT_RANGE, range);
        match builder.stream(self.stream) {
            Ok(req) => self.http.request(req),
            Err(err) => ResponseFuture::failed(err),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    route_test! {
        AddMultipartUploadPart<'_, ()>;
        params(GameId::new(1), ModId::new(2), UploadId::nil())
        route(AddMultipartUploadPart {
            game_id: GameId::new(1),
            mod_id: ModId::new(2),
            upload_id: UploadId::nil(),
        })
        path("/games/1/mods/2/files/multipart?upload_id=00000000-0000-0000-0000-000000000000")
    }
}
