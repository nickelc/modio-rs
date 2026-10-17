use std::fmt;

use crate::client::Client;
use crate::request::route::Route;
use crate::request::{Filter, Output, RequestBuilder, Route as Route2};
use crate::response::ResponseFuture;
use crate::types::{List, User};
use crate::util::{Paginate, Paginator};

/// Get all users muted by the authenticated user.
pub struct GetMutedUsers<'a> {
    http: &'a Client,
    filter: Option<Filter>,
}

impl<'a> GetMutedUsers<'a> {
    pub(crate) const fn new(http: &'a Client) -> Self {
        Self { http, filter: None }
    }

    pub fn filter(mut self, filter: Filter) -> Self {
        self.filter = Some(filter);
        self
    }
}

impl Route for GetMutedUsers<'_> {
    type Params = ();

    const METHOD: http::Method = http::Method::POST;
    const TOKEN_REQUIRED: bool = true;

    fn params(&self) -> Self::Params {}

    fn path(_: &Self::Params) -> impl fmt::Display {
        "/me/users/muted"
    }
}

impl IntoFuture for GetMutedUsers<'_> {
    type Output = Output<List<User>>;
    type IntoFuture = ResponseFuture<List<User>>;

    fn into_future(self) -> Self::IntoFuture {
        let mut builder = RequestBuilder::from_route2::<Self>(());
        if let Some(filter) = self.filter {
            builder = builder.filter(filter);
        }
        match builder.empty() {
            Ok(req) => self.http.request(req),
            Err(err) => ResponseFuture::failed(err),
        }
    }
}

impl<'a> Paginate<'a> for GetMutedUsers<'a> {
    type Output = User;

    fn paged(&'a self) -> Paginator<'a, Self::Output> {
        let route = Route2::UserMuted;

        Paginator::new(self.http, route, self.filter.clone())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    route_test! {
        GetMutedUsers<'_>;
        params()
        route(UserMuted)
        path("/me/users/muted")
    }
}
