use std::fmt;

use serde_derive::Serialize;

use crate::client::Client;
use crate::request::route::Route;
use crate::request::{Output, RequestBuilder};
use crate::response::ResponseFuture;
use crate::types::Message;

/// Request a security code for a user.
pub struct EmailRequest<'a> {
    http: &'a Client,
    fields: EmailRequestFields<'a>,
}

#[derive(Serialize)]
struct EmailRequestFields<'a> {
    email: &'a str,
}

impl<'a> EmailRequest<'a> {
    pub(crate) const fn new(http: &'a Client, email: &'a str) -> Self {
        Self {
            http,
            fields: EmailRequestFields { email },
        }
    }
}

impl Route for EmailRequest<'_> {
    type Params = ();

    const METHOD: http::Method = http::Method::POST;
    const TOKEN_REQUIRED: bool = false;

    fn params(&self) -> Self::Params {}

    fn path(_: &Self::Params) -> impl fmt::Display {
        "/oauth/emailrequest"
    }
}

impl IntoFuture for EmailRequest<'_> {
    type Output = Output<Message>;
    type IntoFuture = ResponseFuture<Message>;

    fn into_future(self) -> Self::IntoFuture {
        match RequestBuilder::from_route2::<Self>(()).form(&self.fields) {
            Ok(req) => self.http.request(req),
            Err(err) => ResponseFuture::failed(err),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    route_test! {
        EmailRequest<'_>;
        params()
        route(OAuthEmailRequest)
        path("/oauth/emailrequest")
    }
}
