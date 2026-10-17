use std::fmt;

use crate::client::Client;
use crate::request::route::Route;
use crate::request::{Filter, Output, RequestBuilder, Route as Route2};
use crate::response::ResponseFuture;
use crate::types::List;
use crate::types::mods::Mod;
use crate::util::{Paginate, Paginator};

/// Get all mod the authenticated user is subscribed to.
pub struct GetUserSubscriptions<'a> {
    http: &'a Client,
    filter: Option<Filter>,
}

impl<'a> GetUserSubscriptions<'a> {
    pub(crate) const fn new(http: &'a Client) -> Self {
        Self { http, filter: None }
    }

    pub fn filter(mut self, filter: Filter) -> Self {
        self.filter = Some(filter);
        self
    }
}

impl Route for GetUserSubscriptions<'_> {
    type Params = ();

    const METHOD: http::Method = http::Method::GET;
    const TOKEN_REQUIRED: bool = true;

    fn params(&self) -> Self::Params {}

    fn path(_: &Self::Params) -> impl fmt::Display {
        "/me/subscribed"
    }
}

impl IntoFuture for GetUserSubscriptions<'_> {
    type Output = Output<List<Mod>>;
    type IntoFuture = ResponseFuture<List<Mod>>;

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

impl<'a> Paginate<'a> for GetUserSubscriptions<'a> {
    type Output = Mod;

    fn paged(&'a self) -> Paginator<'a, Self::Output> {
        let route = Route2::UserSubscriptions;

        Paginator::new(self.http, route, self.filter.clone())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    route_test! {
        GetUserSubscriptions<'_>;
        params()
        route(UserSubscriptions)
        path("/me/subscribed")
    }
}
