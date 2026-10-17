use std::fmt;

use crate::client::Client;
use crate::request::route::Route;
use crate::request::{Output, RequestBuilder};
use crate::response::ResponseFuture;
use crate::types::User;

/// Get the authenticated user details.
pub struct GetAuthenticatedUser<'a> {
    http: &'a Client,
}

impl<'a> GetAuthenticatedUser<'a> {
    pub(crate) const fn new(http: &'a Client) -> Self {
        Self { http }
    }
}

impl Route for GetAuthenticatedUser<'_> {
    type Params = ();

    const METHOD: http::Method = http::Method::GET;
    const TOKEN_REQUIRED: bool = true;

    fn params(&self) -> Self::Params {}

    fn path(_: &Self::Params) -> impl fmt::Display {
        "/me"
    }
}

impl IntoFuture for GetAuthenticatedUser<'_> {
    type Output = Output<User>;
    type IntoFuture = ResponseFuture<User>;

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
        GetAuthenticatedUser<'_>;
        params()
        route(UserAuthenticated)
        path("/me")
    }
}
