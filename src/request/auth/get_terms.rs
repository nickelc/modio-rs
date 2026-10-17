use std::fmt;

use crate::client::Client;
use crate::request::route::Route;
use crate::request::{Output, RequestBuilder};
use crate::response::ResponseFuture;
use crate::types::auth::Terms;

/// Retrieve texts and links for a users agreement and consent.
pub struct GetTerms<'a> {
    http: &'a Client,
}

impl<'a> GetTerms<'a> {
    pub(crate) const fn new(http: &'a Client) -> Self {
        Self { http }
    }
}

impl Route for GetTerms<'_> {
    type Params = ();

    const METHOD: http::Method = http::Method::GET;
    const TOKEN_REQUIRED: bool = false;

    fn params(&self) -> Self::Params {}

    fn path(_: &Self::Params) -> impl fmt::Display {
        "/authenticate/terms"
    }
}

impl IntoFuture for GetTerms<'_> {
    type Output = Output<Terms>;
    type IntoFuture = ResponseFuture<Terms>;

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
        GetTerms<'_>;
        params()
        route(Terms)
        path("/authenticate/terms")
    }
}
