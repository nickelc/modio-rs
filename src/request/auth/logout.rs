use std::fmt;

use crate::client::Client;
use crate::request::route::Route;
use crate::request::{Output, RequestBuilder};
use crate::response::{NoContent, ResponseFuture};

/// Log out by revoking the current access token.
pub struct Logout<'a> {
    http: &'a Client,
}

impl<'a> Logout<'a> {
    pub(crate) const fn new(http: &'a Client) -> Self {
        Self { http }
    }
}

impl Route for Logout<'_> {
    type Params = ();

    const METHOD: http::Method = http::Method::POST;
    const TOKEN_REQUIRED: bool = true;

    fn params(&self) -> Self::Params {}

    fn path(_: &Self::Params) -> impl fmt::Display {
        "/oauth/logout"
    }
}

impl IntoFuture for Logout<'_> {
    type Output = Output<NoContent>;
    type IntoFuture = ResponseFuture<NoContent>;

    fn into_future(self) -> Self::IntoFuture {
        match RequestBuilder::from_route2::<Self>(()).empty() {
            Ok(req) => self.http.request(req),
            Err(err) => ResponseFuture::failed(err),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    route_test! {
        Logout<'_>;
        params()
        route(OAuthLogout)
        path("/oauth/logout")
    }
}
