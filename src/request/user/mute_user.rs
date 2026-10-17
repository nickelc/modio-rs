use std::fmt;

use crate::client::Client;
use crate::request::route::Route;
use crate::request::{Output, RequestBuilder};
use crate::response::{NoContent, ResponseFuture};
use crate::types::id::UserId;

/// Mute a user.
pub struct MuteUser<'a> {
    http: &'a Client,
    user_id: UserId,
}

impl<'a> MuteUser<'a> {
    pub(crate) const fn new(http: &'a Client, user_id: UserId) -> Self {
        Self { http, user_id }
    }
}

impl Route for MuteUser<'_> {
    type Params = UserId;

    const METHOD: http::Method = http::Method::POST;
    const TOKEN_REQUIRED: bool = true;

    fn params(&self) -> Self::Params {
        self.user_id
    }

    fn path(user_id: &Self::Params) -> impl fmt::Display {
        path!("/users/", user_id, "/mute")
    }
}

impl IntoFuture for MuteUser<'_> {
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
        MuteUser<'_>;
        params(UserId::new(1))
        route(MuteUser { user_id: UserId::new(1) })
        path("/users/1/mute")
    }
}
