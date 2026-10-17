use std::fmt;

use crate::client::Client;
use crate::request::route::Route;
use crate::request::{Filter, Output, RequestBuilder, Route as Route2};
use crate::response::ResponseFuture;
use crate::types::List;
use crate::types::mods::Rating;
use crate::util::{Paginate, Paginator};

/// Get all mod ratings submitted by the authenticated user.
pub struct GetUserRatings<'a> {
    http: &'a Client,
    filter: Option<Filter>,
}

impl<'a> GetUserRatings<'a> {
    pub(crate) const fn new(http: &'a Client) -> Self {
        Self { http, filter: None }
    }

    pub fn filter(mut self, filter: Filter) -> Self {
        self.filter = Some(filter);
        self
    }
}

impl Route for GetUserRatings<'_> {
    type Params = ();

    const METHOD: http::Method = http::Method::GET;
    const TOKEN_REQUIRED: bool = true;

    fn params(&self) -> Self::Params {}

    fn path(_: &Self::Params) -> impl fmt::Display {
        "/me/ratings"
    }
}

impl IntoFuture for GetUserRatings<'_> {
    type Output = Output<List<Rating>>;
    type IntoFuture = ResponseFuture<List<Rating>>;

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

impl<'a> Paginate<'a> for GetUserRatings<'a> {
    type Output = Rating;

    fn paged(&'a self) -> Paginator<'a, Self::Output> {
        let route = Route2::UserRatings;

        Paginator::new(self.http, route, self.filter.clone())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    route_test! {
        GetUserRatings<'_>;
        params()
        route(UserRatings)
        path("/me/ratings")
    }
}
